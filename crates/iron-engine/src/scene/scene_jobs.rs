use crate::{EngineError, EngineResult, JobSystem, Parallel, ThreadPoolError};
use std::sync::Mutex;

struct Chunk<T, R> {
    inputs: Vec<T>,
    outputs: Vec<R>,
}

pub(super) struct SceneJobs<T, R> {
    available: Mutex<Vec<Chunk<T, R>>>,
}

impl<T: Send + 'static, R: Send + 'static> SceneJobs<T, R> {
    pub fn new() -> Self {
        Self {
            available: Mutex::new(Vec::new()),
        }
    }
    pub fn run(
        &self,
        jobs: &JobSystem,
        count: usize,
        mut inputs: impl Iterator<Item = T>,
        operation: impl Fn(T) -> EngineResult<R> + Clone + Send + 'static,
        mut consume: impl FnMut(usize, R),
    ) -> EngineResult<()> {
        let error = |e: ThreadPoolError| EngineError(e.to_string());
        let size = Parallel::chunk_size(count, jobs.worker_count());
        let mut available = self
            .available
            .lock()
            .map_err(|_| EngineError("Scene job storage poisoned".into()))?;
        let mut handles = Vec::with_capacity(count.div_ceil(size));
        for _ in (0..count).step_by(size) {
            let mut chunk = available.pop().unwrap_or_else(|| Chunk {
                inputs: Vec::with_capacity(size),
                outputs: Vec::with_capacity(size),
            });
            chunk.inputs.extend(inputs.by_ref().take(size));
            let op = operation.clone();
            handles.push(
                jobs.submit(move || {
                    let result: EngineResult<()> = chunk.inputs.drain(..).try_for_each(|input| {
                        chunk.outputs.push(op(input)?);
                        Ok(())
                    });
                    (chunk, result)
                })
                .map_err(error)?,
            );
        }
        let mut index = 0;
        let mut failure = None;
        for handle in handles {
            match handle.wait() {
                Ok((mut chunk, result)) => {
                    if let Err(e) = result {
                        failure.get_or_insert(e);
                    }
                    if failure.is_none() {
                        for output in chunk.outputs.drain(..) {
                            consume(index, output);
                            index += 1;
                        }
                    } else {
                        chunk.outputs.clear();
                    }
                    available.push(chunk);
                }
                Err(e) => {
                    failure.get_or_insert_with(|| error(e));
                }
            }
        }
        if let Some(e) = failure {
            return Err(e);
        }
        debug_assert_eq!(index, count);
        Ok(())
    }
}
