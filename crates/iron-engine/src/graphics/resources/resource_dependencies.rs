use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

#[derive(Debug)]
pub struct ResourceDependencies<K> {
    dependencies: HashMap<K, HashSet<K>>,
    dependents: HashMap<K, HashSet<K>>,
}

impl<K> Default for ResourceDependencies<K> {
    fn default() -> Self {
        Self {
            dependencies: HashMap::new(),
            dependents: HashMap::new(),
        }
    }
}

impl<K> ResourceDependencies<K>
where
    K: Copy + Eq + Hash,
{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn dependency_count(&self) -> usize {
        self.dependencies.values().map(HashSet::len).sum()
    }

    pub fn dependencies(&self, resource: K) -> impl Iterator<Item = K> + '_ {
        self.dependencies
            .get(&resource)
            .into_iter()
            .flatten()
            .copied()
    }

    pub fn dependents(&self, resource: K) -> impl Iterator<Item = K> + '_ {
        self.dependents
            .get(&resource)
            .into_iter()
            .flatten()
            .copied()
    }

    pub fn is_in_use(&self, resource: K) -> bool {
        self.dependents
            .get(&resource)
            .is_some_and(|entries| !entries.is_empty())
    }

    pub fn can_destroy(&self, resource: K) -> bool {
        !self.is_in_use(resource)
    }

    pub fn depends_on(&self, resource: K, dependency: K) -> bool {
        let mut pending = vec![resource];
        let mut visited = HashSet::new();

        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }

            for next in self.dependencies(current) {
                if next == dependency {
                    return true;
                }

                pending.push(next);
            }
        }

        false
    }

    pub fn add(&mut self, resource: K, dependency: K) -> bool {
        if resource == dependency || self.depends_on(dependency, resource) {
            return false;
        }

        let inserted = self
            .dependencies
            .entry(resource)
            .or_default()
            .insert(dependency);

        if inserted {
            self.dependents
                .entry(dependency)
                .or_default()
                .insert(resource);
        }

        inserted
    }

    pub fn remove(&mut self, resource: K, dependency: K) -> bool {
        let removed = self
            .dependencies
            .get_mut(&resource)
            .is_some_and(|entries| entries.remove(&dependency));

        if !removed {
            return false;
        }

        if let Some(entries) = self.dependents.get_mut(&dependency) {
            entries.remove(&resource);
        }

        self.dependencies.retain(|_, entries| !entries.is_empty());

        self.dependents.retain(|_, entries| !entries.is_empty());

        true
    }

    pub fn remove_resource(&mut self, resource: K) -> bool {
        if self.is_in_use(resource) {
            return false;
        }

        let dependencies = self.dependencies.remove(&resource);

        if let Some(dependencies) = dependencies {
            for dependency in dependencies {
                if let Some(entries) = self.dependents.get_mut(&dependency) {
                    entries.remove(&resource);
                }
            }
        }

        self.dependents.remove(&resource);

        self.dependents.retain(|_, entries| !entries.is_empty());

        true
    }

    pub fn clear(&mut self) {
        self.dependencies.clear();
        self.dependents.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_dependencies_are_registered() {
        let mut graph = ResourceDependencies::new();

        assert!(graph.add(1, 2));
        assert!(graph.depends_on(1, 2));
        assert!(graph.is_in_use(2));
        assert!(!graph.can_destroy(2));
    }

    #[test]
    fn transitive_dependencies_are_detected() {
        let mut graph = ResourceDependencies::new();

        graph.add(1, 2);
        graph.add(2, 3);

        assert!(graph.depends_on(1, 3));
    }

    #[test]
    fn cycles_are_rejected() {
        let mut graph = ResourceDependencies::new();

        graph.add(1, 2);
        graph.add(2, 3);

        assert!(!graph.add(3, 1));
        assert!(!graph.add(1, 1));
    }

    #[test]
    fn duplicate_dependencies_are_rejected() {
        let mut graph = ResourceDependencies::new();

        assert!(graph.add(1, 2));
        assert!(!graph.add(1, 2));
        assert_eq!(graph.dependency_count(), 1);
    }

    #[test]
    fn used_resources_cannot_be_removed() {
        let mut graph = ResourceDependencies::new();

        graph.add(1, 2);

        assert!(!graph.remove_resource(2));
        assert!(graph.remove_resource(1));
        assert!(graph.remove_resource(2));
    }

    #[test]
    fn removing_dependency_releases_resource() {
        let mut graph = ResourceDependencies::new();

        graph.add(1, 2);
        graph.remove(1, 2);

        assert!(graph.can_destroy(2));
        assert_eq!(graph.dependency_count(), 0);
    }
}
