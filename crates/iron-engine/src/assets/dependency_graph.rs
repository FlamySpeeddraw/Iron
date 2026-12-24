use crate::{EngineError, EngineResult};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

struct Node {
    id: Arc<str>,
    dependencies: Vec<usize>,
    dependents: Vec<usize>,
}

#[derive(Default)]
pub struct AssetDependencyGraph {
    nodes: Vec<Node>,
    index: HashMap<Arc<str>, usize>,
}

impl AssetDependencyGraph {
    pub(super) fn index(&self, id: &str) -> Option<usize> {
        self.index.get(id).copied()
    }
    fn resolve(&self, id: &str) -> EngineResult<usize> {
        self.index(id)
            .ok_or_else(|| EngineError(format!("Unknown asset {id:?}")))
    }
    fn edges(&self, id: &str, dependencies: &[String]) -> EngineResult<Vec<usize>> {
        let mut seen = HashSet::with_capacity(dependencies.len());
        dependencies
            .iter()
            .map(|name| {
                if id == name {
                    return Err(EngineError(format!("Dependency cycle at {id}")));
                }
                let target = self.resolve(name)?;
                if !seen.insert(target) {
                    return Err(EngineError(format!("Duplicate dependency {name} for {id}")));
                }
                Ok(target)
            })
            .collect()
    }
    pub fn insert(&mut self, id: &str, dependencies: &[String]) -> EngineResult<()> {
        if id.trim().is_empty() || self.index.contains_key(id) {
            return Err(EngineError(format!("Empty or duplicate ID {id:?}")));
        }
        let dependencies = self.edges(id, dependencies)?;
        let index = self.nodes.len();
        let id = Arc::<str>::from(id);
        for &dep in &dependencies {
            self.nodes[dep].dependents.push(index)
        }
        self.index.insert(id.clone(), index);
        self.nodes.push(Node {
            id,
            dependencies,
            dependents: Vec::new(),
        });
        Ok(())
    }
    pub fn set_dependencies(&mut self, id: &str, dependencies: &[String]) -> EngineResult<()> {
        let index = self.resolve(id)?;
        let next = self.edges(id, dependencies)?;
        let downstream = self.walk(index, true).into_iter().collect::<HashSet<_>>();
        if let Some(&dep) = next.iter().find(|i| downstream.contains(i)) {
            return Err(EngineError(format!(
                "Dependency cycle between {id} and {}",
                self.nodes[dep].id
            )));
        }
        let old = std::mem::take(&mut self.nodes[index].dependencies);
        for dep in old {
            self.nodes[dep].dependents.retain(|&i| i != index)
        }
        for &dep in &next {
            self.nodes[dep].dependents.push(index)
        }
        self.nodes[index].dependencies = next;
        Ok(())
    }
    pub(super) fn dependency_indices(&self, index: usize) -> &[usize] {
        &self.nodes[index].dependencies
    }
    fn neighbors(&self, index: usize, reverse: bool) -> &[usize] {
        let node = &self.nodes[index];
        if reverse {
            &node.dependents
        } else {
            &node.dependencies
        }
    }
    fn walk(&self, root: usize, reverse: bool) -> Vec<usize> {
        let mut seen = HashSet::new();
        let mut stack = vec![(root, false)];
        let mut order = Vec::new();
        while let Some((index, expanded)) = stack.pop() {
            if expanded {
                order.push(index)
            } else if seen.insert(index) {
                stack.push((index, true));
                stack.extend(
                    self.neighbors(index, reverse)
                        .iter()
                        .rev()
                        .map(|&i| (i, false)),
                );
            }
        }
        order.pop();
        if reverse {
            order.reverse()
        }
        order
    }
    fn names(&self, indices: impl Iterator<Item = usize>) -> Vec<&str> {
        indices.map(|i| self.nodes[i].id.as_ref()).collect()
    }
    pub fn dependencies(&self, id: &str) -> EngineResult<Vec<&str>> {
        Ok(self.names(self.nodes[self.resolve(id)?].dependencies.iter().copied()))
    }
    pub fn dependents(&self, id: &str) -> EngineResult<Vec<&str>> {
        Ok(self.names(self.nodes[self.resolve(id)?].dependents.iter().copied()))
    }
    pub fn transitive_dependencies(&self, id: &str) -> EngineResult<Vec<&str>> {
        Ok(self.names(self.walk(self.resolve(id)?, false).into_iter()))
    }
    pub fn transitive_dependents(&self, id: &str) -> EngineResult<Vec<&str>> {
        Ok(self.names(self.walk(self.resolve(id)?, true).into_iter()))
    }
    pub(super) fn affected(&self, id: &str) -> EngineResult<impl Iterator<Item = usize> + use<>> {
        let root = self.resolve(id)?;
        Ok(std::iter::once(root).chain(self.walk(root, true)))
    }
}
