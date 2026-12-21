use std::time::{Duration, Instant};

use super::{CompiledRenderGraph, RenderGraph, RenderGraphError, RenderGraphResult, RenderPass};

#[derive(Debug, Default)]
pub struct RenderGraphExecutor {
    executed_passes: usize,
    execution_time: Duration,
}

impl RenderGraphExecutor {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn executed_passes(&self) -> usize {
        self.executed_passes
    }

    pub const fn execution_time(&self) -> Duration {
        self.execution_time
    }

    pub fn execution_time_ms(&self) -> f64 {
        self.execution_time.as_secs_f64() * 1000.0
    }

    pub fn reset(&mut self) {
        self.executed_passes = 0;
        self.execution_time = Duration::ZERO;
    }

    pub fn execute<F>(
        &mut self,
        graph: &RenderGraph,
        compiled: &CompiledRenderGraph,
        mut execute_pass: F,
    ) -> RenderGraphResult<()>
    where
        F: FnMut(usize, &RenderPass) -> RenderGraphResult<()>,
    {
        self.reset();

        if !compiled.is_current(graph) {
            return Err(RenderGraphError::StaleCompilation);
        }

        let started_at = Instant::now();

        let result = (|| {
            for (index, pass_id) in compiled.execution_order().iter().enumerate() {
                let pass = graph
                    .pass(*pass_id)
                    .ok_or(RenderGraphError::PassNotFound(*pass_id))?;

                execute_pass(index, pass)?;

                self.executed_passes += 1;
            }

            Ok(())
        })();

        self.execution_time = started_at.elapsed();

        result
    }
}
