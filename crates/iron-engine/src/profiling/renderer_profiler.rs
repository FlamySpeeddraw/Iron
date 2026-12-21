use std::time::{Duration, Instant};

use super::{
    CpuProfiler, DrawStatistics, FrameSample, GpuProfiler, GpuSample, GpuTimerId,
    PerformanceHistory, PerformanceSnapshot, ProfilerConfig, ResourcePerformanceMetrics,
};

pub(crate) struct RendererProfiler {
    config: ProfilerConfig,
    cpu: CpuProfiler,
    gpu: Option<GpuProfiler>,
    history: PerformanceHistory,
    drawing: DrawStatistics,
    resources: ResourcePerformanceMetrics,
    frame_index: u64,
    frame_start: Option<Instant>,
    previous_frame_start: Option<Instant>,
    frame_time: Duration,
    frame_timer: Option<GpuTimerId>,
    resolved_samples: Vec<GpuSample>,
    latest: Option<PerformanceSnapshot>,
}

impl RendererProfiler {
    pub(crate) fn new() -> Self {
        let config = ProfilerConfig::default();
        let cpu = CpuProfiler::new();

        cpu.set_enabled(false);

        Self {
            config,
            cpu,
            gpu: None,
            history: PerformanceHistory::new(config.history_capacity),
            drawing: DrawStatistics::default(),
            resources: ResourcePerformanceMetrics::default(),
            frame_index: 0,
            frame_start: None,
            previous_frame_start: None,
            frame_time: Duration::ZERO,
            frame_timer: None,
            resolved_samples: Vec::new(),
            latest: None,
        }
    }

    pub(crate) fn configure(
        &mut self,
        gl: &glow::Context,
        config: ProfilerConfig,
    ) -> Result<(), String> {
        if self.frame_start.is_some() {
            return Err("Cannot configure profiling during an active frame".to_owned());
        }

        let gpu = if config.enabled && config.gpu.enabled {
            Some(unsafe { GpuProfiler::new(gl, config.gpu)? })
        } else {
            None
        };

        self.shutdown(gl);

        self.config = config;
        self.gpu = gpu;

        self.cpu.clear();
        self.cpu.set_enabled(config.enabled && config.cpu_enabled);

        self.history = PerformanceHistory::new(config.history_capacity);

        self.drawing.reset();
        self.resources.reset();
        self.latest = None;
        self.previous_frame_start = None;
        self.frame_time = Duration::ZERO;

        Ok(())
    }

    pub(crate) fn begin_frame(&mut self, gl: &glow::Context, now: Instant) {
        if !self.config.enabled || self.frame_start.is_some() {
            return;
        }

        self.poll(gl);

        self.drawing.reset();

        self.frame_time = self
            .previous_frame_start
            .map(|previous| now.duration_since(previous))
            .unwrap_or(Duration::ZERO);

        self.previous_frame_start = Some(now);
        self.frame_start = Some(now);

        self.frame_timer = self.begin_gpu_scope(gl, "frame");
    }

    pub(crate) fn end_frame(&mut self, gl: &glow::Context) {
        let Some(start) = self.frame_start.take() else {
            return;
        };

        if let Some(timer) = self.frame_timer.take() {
            self.end_gpu_scope(gl, timer);
        }

        if let Some(gpu) = self.gpu.as_mut() {
            gpu.discard_unfinished();
        }
        let cpu_time = start.elapsed();

        let frame = FrameSample {
            frame_index: self.frame_index,
            frame_time: self.frame_time,
            cpu_time,
            gpu_time: None,
            presentation_time: None,
        };

        self.history.push(frame);

        self.latest = Some(PerformanceSnapshot {
            frame,
            drawing: self.drawing,
            resources: self.resources,
        });

        self.resources.reset();
        self.frame_index = self.frame_index.wrapping_add(1);

        self.poll(gl);
    }

    pub(crate) fn begin_gpu_scope(&mut self, gl: &glow::Context, name: &str) -> Option<GpuTimerId> {
        self.frame_start?;

        let gpu = self.gpu.as_mut()?;

        match unsafe { gpu.begin(gl, self.frame_index, name) } {
            Ok(timer) => timer,
            Err(error) => {
                gpu.record_failed_query();
                eprintln!("[GPU Profiler] {error}");
                None
            }
        }
    }

    pub(crate) fn end_gpu_scope(&mut self, gl: &glow::Context, timer: GpuTimerId) -> bool {
        self.gpu
            .as_mut()
            .is_some_and(|gpu| unsafe { gpu.end(gl, timer) })
    }

    fn poll(&mut self, gl: &glow::Context) {
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };

        self.resolved_samples.clear();

        unsafe {
            gpu.poll(gl, &mut self.resolved_samples);
        }

        for sample in self.resolved_samples.drain(..) {
            self.history.record_gpu_sample(&sample);
            if sample.name.as_ref() != "frame" {
                continue;
            }

            self.history
                .update_gpu_time(sample.frame_index, sample.duration);

            if let Some(latest) = self.latest.as_mut()
                && latest.frame.frame_index == sample.frame_index
            {
                latest.frame.gpu_time = Some(sample.duration);
            }
        }
    }

    pub(crate) fn record_shader_change(&mut self) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_shader_change();
        }
    }

    pub(crate) fn record_texture_change(&mut self) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_texture_change();
        }
    }

    pub(crate) fn record_render_state_change(&mut self) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_render_state_change();
        }
    }

    pub(crate) fn record_memory(&mut self, statistics: crate::ResourceStatistics) {
        if let Some(snapshot) = self.latest.as_mut() {
            snapshot.resources.memory = statistics;
        }
    }

    pub(crate) fn measures_resources(&self) -> bool {
        self.config.enabled && self.config.resource_metrics_enabled
    }

    pub(crate) fn resource_metrics(&mut self) -> Option<&mut ResourcePerformanceMetrics> {
        self.measures_resources().then_some(&mut self.resources)
    }

    pub(crate) fn transfer_start(&self) -> Option<Instant> {
        self.measures_resources().then(Instant::now)
    }

    pub(crate) fn record_readback(&mut self, start: Option<Instant>, bytes: usize) {
        if let Some(start) = start {
            self.resources.readback_time =
                self.resources.readback_time.saturating_add(start.elapsed());
            self.resources.readback_bytes =
                self.resources.readback_bytes.saturating_add(bytes as u64);
        }
    }

    pub(crate) fn record_transfer(&mut self, start: Option<Instant>) {
        if let Some(start) = start {
            self.resources.record_transfer_time(start.elapsed());
        }
    }

    pub(crate) fn record_indirect_draw(&mut self, indexed: bool, count: u64) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_indirect_draw(indexed, count)
        }
    }
    pub(crate) fn record_draw(&mut self, count: u64) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_draw(count);
        }
    }

    pub(crate) fn record_indexed_draw(&mut self, count: u64) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_indexed_draw(count);
        }
    }

    pub(crate) fn record_indexed_instanced_draw(&mut self, count: u64, instances: u64) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_indexed_instanced_draw(count, instances);
        }
    }

    pub(crate) fn record_compute_dispatch(&mut self, x: u32, y: u32, z: u32) {
        if self.config.enabled && self.config.draw_statistics_enabled {
            self.drawing.record_compute_dispatch(x, y, z);
        }
    }

    pub(crate) fn cpu(&self) -> &CpuProfiler {
        &self.cpu
    }

    pub(crate) fn history(&self) -> &PerformanceHistory {
        &self.history
    }

    pub(crate) fn latest(&self) -> Option<PerformanceSnapshot> {
        self.latest
    }

    pub(crate) fn gpu(&self) -> Option<&GpuProfiler> {
        self.gpu.as_ref()
    }

    pub(crate) fn shutdown(&mut self, gl: &glow::Context) {
        if let Some(mut gpu) = self.gpu.take() {
            unsafe {
                gpu.destroy(gl);
            }
        }

        self.cpu.set_enabled(false);
        self.config.enabled = false;
        self.frame_start = None;
        self.frame_timer = None;
    }

    pub(crate) fn enabled(&self) -> bool {
        self.config.enabled
    }

    pub(crate) fn record_presentation(&mut self, duration: Duration) {
        if !self.config.enabled {
            return;
        }

        let Some(snapshot) = self.latest.as_mut() else {
            return;
        };

        snapshot.frame.presentation_time = Some(duration);

        self.history
            .update_presentation_time(snapshot.frame.frame_index, duration);
    }

    pub(crate) fn record_resource_creation(&mut self) {
        if self.config.enabled && self.config.resource_metrics_enabled {
            self.resources.record_creation();
        }
    }

    pub(crate) fn record_resource_destruction(&mut self) {
        if self.config.enabled && self.config.resource_metrics_enabled {
            self.resources.record_destruction();
        }
    }

    pub(crate) fn record_buffer_upload(&mut self, bytes: u64) {
        if self.config.enabled && self.config.resource_metrics_enabled {
            self.resources.record_buffer_upload(bytes);
        }
    }

    pub(crate) fn record_texture_upload(&mut self, bytes: u64) {
        if self.config.enabled && self.config.resource_metrics_enabled {
            self.resources.record_texture_upload(bytes);
        }
    }
}
