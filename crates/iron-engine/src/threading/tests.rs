use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::*;

#[test]
fn thread_pool_creation() {
    let pool = ThreadPool::new(4).unwrap();

    assert_eq!(pool.worker_count(), 4);
    assert!(pool.is_idle());
    assert!(!pool.is_closed());
}

#[test]
fn invalid_worker_count() {
    assert!(matches!(
        ThreadPool::new(0),
        Err(ThreadPoolError::InvalidWorkerCount)
    ));
}

#[test]
fn thread_pool_execution() {
    let pool = ThreadPool::new(4).unwrap();
    let counter = Arc::new(AtomicUsize::new(0));

    for _ in 0..1000 {
        let counter = Arc::clone(&counter);

        pool.execute(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        })
        .unwrap();
    }

    pool.wait_idle();

    assert_eq!(counter.load(Ordering::Relaxed), 1000);
    assert!(pool.is_idle());
}

#[test]
fn thread_pool_shutdown() {
    let mut pool = ThreadPool::new(2).unwrap();

    pool.shutdown();

    assert!(pool.is_closed());
    assert_eq!(pool.worker_count(), 0);

    assert_eq!(pool.execute(|| {}), Err(ThreadPoolError::PoolClosed),);
}

#[test]
fn shutdown_finishes_pending_jobs() {
    let mut pool = ThreadPool::new(2).unwrap();
    let counter = Arc::new(AtomicUsize::new(0));

    for _ in 0..100 {
        let counter = Arc::clone(&counter);

        pool.execute(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        })
        .unwrap();
    }

    pool.shutdown();

    assert_eq!(counter.load(Ordering::Relaxed), 100);
}

#[test]
fn job_result() {
    let jobs = JobSystem::new(2).unwrap();

    let handle = jobs.submit(|| 21 * 2).unwrap();

    assert_eq!(handle.wait().unwrap(), 42);
}

#[test]
fn job_panic_is_reported() {
    let jobs = JobSystem::new(2).unwrap();

    let handle = jobs
        .submit(|| {
            panic!("Test panic");
        })
        .unwrap();

    assert_eq!(handle.wait(), Err(ThreadPoolError::JobPanicked),);

    let handle = jobs.submit(|| 42).unwrap();

    assert_eq!(handle.wait().unwrap(), 42);
}

#[test]
fn scheduler_preserves_order() {
    let jobs = JobSystem::new(4).unwrap();
    let scheduler = TaskScheduler::new(&jobs);

    let results = scheduler
        .execute_all((0..100).map(|value| move || value * 2))
        .unwrap();

    let expected: Vec<_> = (0..100).map(|value| value * 2).collect();

    assert_eq!(results, expected);
}

#[test]
fn parallel_map() {
    let jobs = JobSystem::new(4).unwrap();

    let results = Parallel::map(&jobs, (0..1000).collect(), |value| value * 2).unwrap();

    assert_eq!(results.len(), 1000);
    assert_eq!(results[500], 1000);
}

#[test]
fn parallel_map_empty() {
    let jobs = JobSystem::new(2).unwrap();

    let results = Parallel::map(&jobs, Vec::<u32>::new(), |value| value * 2).unwrap();

    assert!(results.is_empty());
}

#[test]
fn parallel_filter() {
    let jobs = JobSystem::new(4).unwrap();

    let results = Parallel::filter(&jobs, (0..1000).collect(), |value| value % 2 == 0).unwrap();

    assert_eq!(results.len(), 500);
    assert_eq!(results[0], 0);
    assert_eq!(results[499], 998);
}

#[test]
fn parallel_filter_map() {
    let jobs = JobSystem::new(4).unwrap();

    let results = Parallel::filter_map(&jobs, (0..100).collect(), |value| {
        if value % 2 == 0 {
            Some(value * 2)
        } else {
            None
        }
    })
    .unwrap();

    assert_eq!(results.len(), 50);
    assert_eq!(results[49], 196);
}

#[test]
fn parallel_culling_statistics() {
    let jobs = JobSystem::new(4).unwrap();
    let culling = ParallelCulling::new(0);

    let result = culling
        .cull(&jobs, (0..1000).collect(), |value| *value < 250)
        .unwrap();

    assert_eq!(result.statistics.tested, 1000);
    assert_eq!(result.statistics.visible, 250);
    assert_eq!(result.statistics.culled, 750);
    assert_eq!(result.visible.len(), 250);
}

#[test]
fn parallel_culling_matches_sequential() {
    let jobs = JobSystem::new(4).unwrap();

    let sequential = ParallelCulling::new(usize::MAX);
    let parallel = ParallelCulling::new(0);

    let first = sequential
        .cull(&jobs, (0..1000).collect(), |value| value % 3 == 0)
        .unwrap();

    let second = parallel
        .cull(&jobs, (0..1000).collect(), |value| value % 3 == 0)
        .unwrap();

    assert_eq!(first.visible, second.visible);
    assert_eq!(first.statistics, second.statistics);
}

#[test]
fn parallel_render_queue() {
    let jobs = JobSystem::new(4).unwrap();
    let builder = ParallelRenderQueue::new(0);

    let queue = builder
        .build_sorted(&jobs, (0..100).rev().collect(), Some, |value| *value)
        .unwrap();

    assert_eq!(queue, (0..100).collect::<Vec<_>>());
}

#[test]
fn parallel_render_queue_filters_items() {
    let jobs = JobSystem::new(4).unwrap();
    let builder = ParallelRenderQueue::new(0);

    let queue = builder
        .build(&jobs, (0..100).collect(), |value| {
            if value % 2 == 0 { Some(value) } else { None }
        })
        .unwrap();

    assert_eq!(queue.len(), 50);
}
