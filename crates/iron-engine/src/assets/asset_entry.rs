#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AssetEntry<I> {
    id: I,
    references: usize,
}

impl<I: Copy> AssetEntry<I> {
    pub(crate) fn new(id: I) -> Self {
        Self { id, references: 1 }
    }

    pub(crate) fn id(&self) -> I {
        self.id
    }

    pub(crate) fn references(&self) -> usize {
        self.references
    }

    pub(crate) fn retain(&mut self) -> bool {
        match self.references.checked_add(1) {
            Some(references) => {
                self.references = references;
                true
            }
            None => false,
        }
    }

    pub(crate) fn release(&mut self) -> bool {
        if self.references <= 1 {
            return false;
        }

        self.references -= 1;

        true
    }
}
