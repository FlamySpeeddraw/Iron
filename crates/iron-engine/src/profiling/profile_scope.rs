use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::time::Instant;

use super::CpuProfiler;

struct ActiveScope {
    profiler_id: usize,
    scope_id: u64,
    name: String,
}

thread_local! {
    static ACTIVE_SCOPES: RefCell<Vec<ActiveScope>> =
        const { RefCell::new(Vec::new()) };

    static NEXT_SCOPE_ID: Cell<u64> =
        const { Cell::new(0) };
}

#[must_use]
pub struct ProfileScope {
    profiler: Option<CpuProfiler>,
    scope_id: u64,
    path: String,
    start: Option<Instant>,
    thread_marker: PhantomData<Rc<()>>,
}

impl ProfileScope {
    pub(crate) fn new(profiler: &CpuProfiler, name: &str) -> Self {
        if !profiler.enabled() {
            return Self {
                profiler: None,
                scope_id: 0,
                path: String::new(),
                start: None,
                thread_marker: PhantomData,
            };
        }

        let profiler_id = profiler.identity();

        let scope_id = NEXT_SCOPE_ID.with(|next| {
            let id = next.get();
            next.set(id.wrapping_add(1));
            id
        });

        let path = ACTIVE_SCOPES.with(|scopes| {
            let mut scopes = scopes.borrow_mut();
            let mut path = String::new();

            for scope in scopes
                .iter()
                .filter(|scope| scope.profiler_id == profiler_id)
            {
                if !path.is_empty() {
                    path.push('/');
                }

                path.push_str(&scope.name);
            }

            if !path.is_empty() {
                path.push('/');
            }

            path.push_str(name);

            scopes.push(ActiveScope {
                profiler_id,
                scope_id,
                name: name.to_owned(),
            });

            path
        });

        Self {
            profiler: Some(profiler.clone()),
            scope_id,
            path,
            start: Some(Instant::now()),
            thread_marker: PhantomData,
        }
    }

    pub fn is_active(&self) -> bool {
        self.start.is_some()
    }

    pub fn finish(mut self) {
        self.complete();
    }

    fn complete(&mut self) {
        let Some(start) = self.start.take() else {
            return;
        };

        let duration = start.elapsed();

        let Some(profiler) = self.profiler.take() else {
            return;
        };

        let profiler_id = profiler.identity();

        let _ = ACTIVE_SCOPES.try_with(|scopes| {
            let mut scopes = scopes.borrow_mut();

            if let Some(index) = scopes.iter().rposition(|scope| {
                scope.profiler_id == profiler_id && scope.scope_id == self.scope_id
            }) {
                scopes.remove(index);
            }
        });

        profiler.record_duration(&self.path, duration);
    }
}

impl Drop for ProfileScope {
    fn drop(&mut self) {
        self.complete();
    }
}
