use super::ShaderVariant;
use crate::{EngineError, EngineResult};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct ShaderPermutations {
    base: ShaderVariant,
    axes: BTreeMap<String, Vec<String>>,
}

impl ShaderPermutations {
    pub fn new(base: ShaderVariant) -> Self {
        Self {
            base,
            ..Default::default()
        }
    }

    pub fn add_axis(
        &mut self,
        name: &str,
        values: impl IntoIterator<Item = impl ToString>,
    ) -> EngineResult<&mut Self> {
        if self.axes.contains_key(name) || self.base.definition(name).is_some() {
            return Err(EngineError::ShaderPreprocessing(format!(
                "Duplicate permutation axis {name}"
            )));
        }
        let mut unique = Vec::new();
        for v in values {
            let value = v.to_string();
            ShaderVariant::validate(name, &value)?;
            if !unique.contains(&value) {
                unique.push(value);
            }
        }
        if unique.is_empty() || self.count().checked_mul(unique.len()).is_none() {
            return Err(EngineError::ShaderPreprocessing(format!(
                "Invalid permutation count for {name}"
            )));
        }
        self.axes.insert(name.to_owned(), unique);
        Ok(self)
    }

    pub fn count(&self) -> usize {
        self.axes.values().map(Vec::len).product()
    }

    pub fn variants(&self) -> impl ExactSizeIterator<Item = ShaderVariant> + '_ {
        (0..self.count()).map(|mut index| {
            let mut variant = self.base.clone();
            for (name, values) in &self.axes {
                variant
                    .definitions
                    .insert(name.clone(), values[index % values.len()].clone());
                index /= values.len();
            }
            variant
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_product_with_unique_values() {
        let mut permutations = ShaderPermutations::default();
        assert_eq!(permutations.count(), 1);
        permutations
            .add_axis("LIGHTS", [1, 2, 2])
            .unwrap()
            .add_axis("FOG", [0, 1])
            .unwrap();
        let variants: std::collections::HashSet<_> = permutations.variants().collect();
        assert_eq!(variants.len(), 4);
        let mut expected = ShaderVariant::default();
        expected
            .define("LIGHTS", 2)
            .unwrap()
            .define("FOG", 1)
            .unwrap();
        assert!(variants.contains(&expected));
        assert!(permutations.add_axis("FOG", [0]).is_err());
        assert!(permutations.add_axis("EMPTY", [] as [u8; 0]).is_err());
    }

    #[test]
    fn rejects_overflow_before_enumeration() {
        let mut permutations = ShaderPermutations::default();
        for i in 0..usize::BITS - 1 {
            permutations.add_axis(&format!("FLAG_{i}"), [0, 1]).unwrap();
        }
        assert!(permutations.add_axis("EXTRA", [0, 1]).is_err());
    }
}
