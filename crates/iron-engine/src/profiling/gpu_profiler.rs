use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use glow::HasContext;

use super::gpu_query_pool::GpuQueryPool;
use super::gpu_timer_query::GpuTimerQuery;
use super::{GpuProfilerConfig, GpuProfilerStatistics, GpuSample, GpuTimerId};

static NEXT_PROFILER_ID: AtomicU64 = AtomicU64::new(1);

pub struct GpuProfiler {
    owner: u64,
    enabled: bool,
    supported: bool,
    next_timer_id: u64,
    max_results_per_poll: usize,
    pool: GpuQueryPool,
    active: HashMap<GpuTimerId, GpuTimerQuery>,
    pending: VecDeque<GpuTimerQuery>,
    statistics: GpuProfilerStatistics,
}

impl GpuProfiler {
    pub(crate) unsafe fn new(
        gl: &glow::Context,
        config: GpuProfilerConfig,
    ) -> Result<Self, String> {
        let config = config.normalized();

        let version = gl.version();

        let supported = !version.is_embedded && (version.major, version.minor) >= (3, 3);

        let mut pool = GpuQueryPool::new(config.max_queries);

        if supported {
            let result = unsafe { pool.reserve(gl, config.initial_query_capacity) };

            if let Err(error) = result {
                unsafe { pool.destroy(gl) };
                return Err(error);
            }
        }

        Ok(Self {
            owner: NEXT_PROFILER_ID.fetch_add(1, Ordering::Relaxed),
            enabled: config.enabled,
            supported,
            next_timer_id: 0,
            max_results_per_poll: config.max_results_per_poll,
            pool,
            active: HashMap::new(),
            pending: VecDeque::new(),
            statistics: GpuProfilerStatistics::new(),
        })
    }

    pub const fn supported(&self) -> bool {
        self.supported
    }

    pub const fn enabled(&self) -> bool {
        self.enabled && self.supported
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub(crate) unsafe fn begin(
        &mut self,
        gl: &glow::Context,
        frame_index: u64,
        name: &'static str,
    ) -> Result<Option<GpuTimerId>, String> {
        if !self.enabled() {
            return Ok(None);
        }

        let Some(start) = (unsafe { self.pool.acquire(gl)? }) else {
            self.statistics.record_dropped_sample();
            return Ok(None);
        };

        let end = match unsafe { self.pool.acquire(gl) } {
            Ok(Some(query)) => query,
            Ok(None) => {
                self.pool.release(start);
                self.statistics.record_dropped_sample();
                return Ok(None);
            }
            Err(error) => {
                self.pool.release(start);
                return Err(error);
            }
        };

        let id = GpuTimerId {
            owner: self.owner,
            value: self.next_timer_id,
        };

        self.next_timer_id = self.next_timer_id.wrapping_add(1);

        unsafe {
            gl.query_counter(start, glow::TIMESTAMP);
        }

        self.active.insert(
            id,
            GpuTimerQuery {
                frame_index,
                name,
                start,
                end,
            },
        );

        Ok(Some(id))
    }

    pub(crate) unsafe fn end(&mut self, gl: &glow::Context, id: GpuTimerId) -> bool {
        let Some(query) = self.active.remove(&id) else {
            return false;
        };

        unsafe {
            gl.query_counter(query.end, glow::TIMESTAMP);
        }

        self.pending.push_back(query);

        true
    }

    pub(crate) unsafe fn poll(&mut self, gl: &glow::Context, output: &mut Vec<GpuSample>) {
        for _ in 0..self.max_results_per_poll {
            let Some(query) = self.pending.front() else {
                break;
            };

            let available =
                unsafe { gl.get_query_parameter_u32(query.end, glow::QUERY_RESULT_AVAILABLE) };

            if available == 0 {
                break;
            }

            let query = self.pending.pop_front().unwrap();

            let mut start = 0_u64;
            let mut end = 0_u64;

            unsafe {
                gl.get_query_parameter_u64_with_offset(
                    query.start,
                    glow::QUERY_RESULT,
                    &mut start as *mut u64 as usize,
                );

                gl.get_query_parameter_u64_with_offset(
                    query.end,
                    glow::QUERY_RESULT,
                    &mut end as *mut u64 as usize,
                );
            }

            self.pool.release(query.start);
            self.pool.release(query.end);

            let Some(nanoseconds) = end.checked_sub(start) else {
                self.statistics.record_dropped_sample();
                continue;
            };

            let sample = GpuSample::new(
                query.frame_index,
                query.name,
                Duration::from_nanos(nanoseconds),
            );

            self.statistics.record(&sample);
            output.push(sample);
        }
    }

    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn allocated_queries(&self) -> usize {
        self.pool.allocated()
    }

    pub fn available_queries(&self) -> usize {
        self.pool.available()
    }

    pub const fn statistics(&self) -> &GpuProfilerStatistics {
        &self.statistics
    }

    pub fn reset_statistics(&mut self) {
        self.statistics.reset();
    }

    pub(crate) unsafe fn destroy(&mut self, gl: &glow::Context) {
        for (_, query) in self.active.drain() {
            self.pool.release(query.start);
            self.pool.release(query.end);
        }

        for query in self.pending.drain(..) {
            self.pool.release(query.start);
            self.pool.release(query.end);
        }

        unsafe { self.pool.destroy(gl) };

        self.enabled = false;
        self.supported = false;
    }
}
