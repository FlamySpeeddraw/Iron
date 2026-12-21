use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use glow::HasContext;

use super::gpu_query_pool::GpuQueryPool;
use super::gpu_timer_query::GpuTimerQuery;
use super::{GpuProfilerConfig, GpuProfilerStatistics, GpuSample, GpuTimerId};

static NEXT_PROFILER_ID: AtomicU64 = AtomicU64::new(1);

pub struct GpuProfiler {
    names: std::collections::HashSet<std::sync::Arc<str>>,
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

        if !supported {
            return Err("GPU profiling requires OpenGL 3.3 timestamp queries".into());
        }

        let mut pool = GpuQueryPool::new(config.max_queries);

        if let Err(error) = unsafe { pool.reserve(gl, config.initial_query_capacity) } {
            unsafe { pool.destroy(gl) };
            return Err(error);
        }

        Ok(Self {
            names: Default::default(),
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
        name: &str,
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

        let name = match self.names.get(name) {
            Some(name) => name.clone(),
            None => {
                let name = std::sync::Arc::<str>::from(name);
                self.names.insert(name.clone());
                name
            }
        };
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

            let (start, end) = unsafe {
                (
                    gl.get_query_parameter_u64(query.start, glow::QUERY_RESULT),
                    gl.get_query_parameter_u64(query.end, glow::QUERY_RESULT),
                )
            };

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

    pub(crate) fn record_failed_query(&mut self) {
        self.statistics.record_dropped_sample();
    }

    pub(crate) fn discard_unfinished(&mut self) {
        for (_, query) in self.active.drain() {
            self.pool.release(query.start);
            self.pool.release(query.end);
            self.statistics.record_dropped_sample();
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
