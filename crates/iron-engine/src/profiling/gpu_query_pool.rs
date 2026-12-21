use glow::{HasContext, NativeQuery};

pub(crate) struct GpuQueryPool {
    available: Vec<NativeQuery>,
    allocated: usize,
    maximum: usize,
}

impl GpuQueryPool {
    pub(crate) fn new(maximum: usize) -> Self {
        Self {
            available: Vec::new(),
            allocated: 0,
            maximum,
        }
    }

    pub(crate) unsafe fn reserve(
        &mut self,
        gl: &glow::Context,
        capacity: usize,
    ) -> Result<(), String> {
        let capacity = capacity.min(self.maximum);

        while self.allocated < capacity {
            let query = unsafe { gl.create_query()? };

            self.available.push(query);
            self.allocated += 1;
        }

        Ok(())
    }

    pub(crate) unsafe fn acquire(
        &mut self,
        gl: &glow::Context,
    ) -> Result<Option<NativeQuery>, String> {
        if let Some(query) = self.available.pop() {
            return Ok(Some(query));
        }

        if self.allocated >= self.maximum {
            return Ok(None);
        }

        let query = unsafe { gl.create_query()? };

        self.allocated += 1;

        Ok(Some(query))
    }

    pub(crate) fn release(&mut self, query: NativeQuery) {
        self.available.push(query);
    }

    pub(crate) fn allocated(&self) -> usize {
        self.allocated
    }

    pub(crate) fn available(&self) -> usize {
        self.available.len()
    }

    pub(crate) unsafe fn destroy(&mut self, gl: &glow::Context) {
        for query in self.available.drain(..) {
            unsafe { gl.delete_query(query) };
        }

        self.allocated = 0;
    }
}
