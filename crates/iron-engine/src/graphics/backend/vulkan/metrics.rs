use super::{BackendResult, VulkanBackend};
use crate::{
    CpuProfiler, GpuProfilerStatistics, GpuSample, GpuSubmissionStatistics, PerformanceHistory,
    PerformanceSnapshot, ResourceStatistics, graphics::DeviceMetrics,
};
use ash::vk;
use std::{sync::Arc, time::Duration};

pub(super) struct Timing {
    name: Arc<str>,
    intervals: Vec<(usize, usize)>,
}
pub(super) fn timings(plan: &super::FramePlan) -> Vec<Timing> {
    let mut ranges = Vec::new();
    let mut compute = Vec::new();
    let mut graphics = Vec::new();
    let mut transfers = Vec::new();
    let end = plan.compiled().pass_count();
    let scene = plan.scene_index();
    for (i, kind) in plan.passes().enumerate() {
        let range = (i, i + 1);
        if kind.is_compute() {
            compute.push(range);
        } else if kind.is_transfer() {
            transfers.push(range);
        } else if i != scene {
            graphics.push(range);
        }
        if (kind.is_compute() && plan.compute_passes() > 1) || (i > scene && end - scene > 2) {
            ranges.push(Timing {
                name: format!("pass/{}", plan.pass_name(i).unwrap()).into(),
                intervals: vec![range],
            });
        }
    }
    let mut add = |name: &str, intervals: Vec<(usize, usize)>| {
        if !intervals.is_empty() {
            ranges.push(Timing {
                name: name.into(),
                intervals,
            });
        }
    };
    add("compute", compute);
    add(
        if plan.hdr() { "scene" } else { "display" },
        vec![(scene, scene + 1)],
    );
    add("composite", graphics);
    add("transfer", transfers);
    add("debug", vec![(end, end + 1)]);
    add("frame", vec![(0, end)]);
    ranges
}
#[derive(Default)]
pub(super) struct Metrics {
    timestamps: Vec<u64>,
    pub pending: Option<PerformanceSnapshot>,
    pub latest: Option<PerformanceSnapshot>,
    pub history: PerformanceHistory,
    pub gpu: GpuProfilerStatistics,
    pub completed: u64,
    pub pending_debug: bool,
    pub transfer_pending: bool,
    pub pending_draw: Option<super::super::Draw>,
}
impl VulkanBackend {
    pub fn device(&self) -> crate::GraphicsDevice<'_> {
        crate::GraphicsDevice { renderer: self }
    }
    pub fn wait_for_submission(&mut self) -> BackendResult<()> {
        if self.failed {
            return Err(super::BackendError(
                "Cannot wait for a failed submission".into(),
            ));
        }
        self.commands.wait()?;
        if let Some(query) = self
            .program
            .as_mut()
            .or(self.retired.as_mut())
            .and_then(|p| p.query.as_mut())
        {
            query.resolve()?;
        }
        self.metrics.transfer_pending = false;
        if let Some(mut snapshot) = self.metrics.pending.take() {
            let extra = self
                .program
                .as_ref()
                .or(self.retired.as_ref())
                .and_then(|program| program.plan.alpha_indirect());
            let indirect = match self.metrics.pending_draw.take() {
                Some(
                    super::super::Draw::Indirect { offset }
                    | super::super::Draw::IndexedIndirect { offset, .. },
                ) => Some(offset),
                _ => None,
            };
            for offset in indirect.into_iter().chain(extra) {
                let storage = &self
                    .program
                    .as_ref()
                    .or(self.retired.as_ref())
                    .ok_or_else(|| super::BackendError("Missing pending draw resources".into()))?
                    .resources
                    .storage;
                let mut args = [0u8; 8];
                storage.mapped(offset + 8, |ptr| unsafe {
                    std::ptr::copy_nonoverlapping(ptr.add(offset), args.as_mut_ptr(), 8)
                })?;
                let vertices = u32::from_ne_bytes(args[..4].try_into().unwrap());
                let instances = u32::from_ne_bytes(args[4..].try_into().unwrap());
                snapshot
                    .drawing
                    .record_instanced_draw(vertices.into(), instances.into());
            }
            let bits = self.device.timestamp_bits;
            self.metrics.completed = snapshot.frame.frame_index;
            if bits > 0 {
                let mask = u64::MAX >> (64 - bits);
                let program = self
                    .program
                    .as_ref()
                    .or(self.retired.as_ref())
                    .ok_or_else(|| super::BackendError("Missing timestamp program".into()))?;
                let timestamps = &mut self.metrics.timestamps;
                timestamps.resize(
                    program.plan.compiled().pass_count()
                        + 1
                        + usize::from(self.metrics.pending_debug),
                    0,
                );
                unsafe {
                    self.device.raw.get_query_pool_results(
                        self.commands.timestamps,
                        0,
                        timestamps,
                        vk::QueryResultFlags::TYPE_64,
                    )?;
                }
                for Timing { name, intervals } in &program.timings {
                    if name.as_ref() == "debug" && !self.metrics.pending_debug {
                        continue;
                    }
                    let ticks = intervals
                        .iter()
                        .map(|&(start, end)| {
                            let end = if name.as_ref() == "frame" {
                                timestamps.len() - 1
                            } else {
                                end
                            };
                            timestamps[end].wrapping_sub(timestamps[start]) & mask
                        })
                        .sum::<u64>();
                    let elapsed = Duration::from_secs_f64(
                        ticks as f64 * self.device.limits.timestamp_period as f64 * 1e-9,
                    );
                    let sample = GpuSample::new(snapshot.frame.frame_index, name.clone(), elapsed);
                    self.metrics.gpu.record(&sample);
                    self.metrics.history.record_gpu_sample(&sample);
                    if name.as_ref() == "frame" {
                        snapshot.frame.gpu_time = Some(elapsed);
                    }
                }
            }
            self.metrics.history.push(snapshot.frame);
            self.metrics.latest = Some(snapshot);
        }
        if self.retired.take().is_some() {
            self.stats.buffer_bytes = 0;
            self.stats.texture_bytes = 0;
        }
        Ok(())
    }
}
impl DeviceMetrics for VulkanBackend {
    fn inspect_resources(&self) -> crate::ResourceInventory {
        self.inventory(self.resource_statistics())
    }
    fn resource_statistics(&self) -> ResourceStatistics {
        let mut live = self.textures.len() + self.buffers.len();
        let mut bytes = self.textures.values().map(|t| t.bytes()).sum::<u64>()
            + self.buffers.values().map(|b| b.size as u64).sum::<u64>();
        if let Some(upload) = &self.upload {
            let (count, size) = upload.statistics();
            live += count;
            bytes += size;
        }
        for program in self
            .program
            .iter()
            .chain(self.saved.values())
            .chain(self.retired.iter())
        {
            bytes += program.resources.storage.size as u64
                + program.resources.texture.bytes()
                + program.targets.bytes
                + program.debug.as_ref().map_or(0, |d| d.bytes());
        }
        let mut unmeasured = 0;
        for program in self.program.iter().chain(self.saved.values()) {
            let debug = usize::from(program.debug.is_some());
            unmeasured += 2 + debug;
            live += program.resource_count();
        }
        ResourceStatistics {
            live_resources: live,
            estimated_gpu_bytes: bytes,
            unmeasured_resources: unmeasured,
            deferred_resources: self
                .retired
                .as_ref()
                .map_or(0, super::Program::resource_count),
        }
    }
    fn submission_statistics(&self) -> GpuSubmissionStatistics {
        GpuSubmissionStatistics {
            last_submission: self.stats.submissions,
            completed_submission: self.metrics.completed,
            pending_fences: usize::from(
                self.metrics.pending.is_some() || self.metrics.transfer_pending,
            ),
            deferred_resources: self
                .retired
                .as_ref()
                .map_or(0, super::Program::resource_count),
        }
    }
    fn profiling_enabled(&self) -> bool {
        self.profiler.enabled()
    }
    fn cpu_profiler(&self) -> &CpuProfiler {
        &self.profiler
    }
    fn performance_history(&self) -> &PerformanceHistory {
        &self.metrics.history
    }
    fn performance_snapshot(&self) -> Option<PerformanceSnapshot> {
        self.metrics.latest
    }
    fn gpu_profiler_statistics(&self) -> Option<&GpuProfilerStatistics> {
        (self.device.timestamp_bits != 0).then_some(&self.metrics.gpu)
    }
}
