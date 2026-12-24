use super::{AssetArchive, AssetEntry, AssetResource, EngineResult};
use crate::AssetDependencyGraph;
use std::collections::HashMap;

impl AssetArchive {
    pub fn dependency_graph(&self) -> &AssetDependencyGraph {
        &self.graph
    }

    pub fn invalidate(&mut self, id: &str) -> EngineResult<()> {
        self.invalid.extend(self.graph.affected(id)?);
        Ok(())
    }

    pub fn invalidated(&self) -> impl Iterator<Item = &str> {
        self.invalid.iter().map(|&i| self.entries[i].id.as_str())
    }

    pub fn reload_invalidated(
        &mut self,
        mut load: impl FnMut(&AssetEntry, &[&AssetResource]) -> EngineResult<AssetResource>,
    ) -> EngineResult<usize> {
        let mut staged = HashMap::with_capacity(self.invalid.len());
        for &index in &self.invalid {
            let entry = &self.entries[index];
            let dependencies = self
                .graph
                .dependency_indices(index)
                .iter()
                .map(|&i| staged.get(&i).unwrap_or(&self.entries[i].resource))
                .collect::<Vec<_>>();
            let resource = load(entry, &dependencies)?;
            if std::mem::discriminant(&entry.resource) != std::mem::discriminant(&resource) {
                return Err(super::error(format!(
                    "Resource type changed for {}",
                    entry.id
                )));
            }
            resource.validate()?;
            staged.insert(index, resource);
        }
        let count = staged.len();
        for (index, resource) in staged {
            self.entries[index].resource = resource
        }
        self.invalid.clear();
        Ok(count)
    }
}
