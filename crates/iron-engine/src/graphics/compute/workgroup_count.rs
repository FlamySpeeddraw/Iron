#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkgroupCount {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl WorkgroupCount {
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    pub const fn one_dimensional(x: u32) -> Self {
        Self::new(x, 1, 1)
    }

    pub const fn two_dimensional(x: u32, y: u32) -> Self {
        Self::new(x, y, 1)
    }

    pub fn from_elements(elements: u32, local_size: u32) -> Option<Self> {
        if elements == 0 || local_size == 0 {
            return None;
        }

        Some(Self::one_dimensional(elements.div_ceil(local_size)))
    }

    pub fn from_dimensions(dimensions: [u32; 3], local_size: [u32; 3]) -> Option<Self> {
        if dimensions.contains(&0) || local_size.contains(&0) {
            return None;
        }

        Some(Self::new(
            dimensions[0].div_ceil(local_size[0]),
            dimensions[1].div_ceil(local_size[1]),
            dimensions[2].div_ceil(local_size[2]),
        ))
    }

    pub const fn is_valid(self) -> bool {
        self.x > 0 && self.y > 0 && self.z > 0
    }

    pub const fn to_array(self) -> [u32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn total(self) -> u128 {
        self.x as u128 * self.y as u128 * self.z as u128
    }
}

impl Default for WorkgroupCount {
    fn default() -> Self {
        Self::new(1, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_workgroup_count() {
        assert_eq!(WorkgroupCount::default(), WorkgroupCount::new(1, 1, 1),);
    }

    #[test]
    fn exact_division() {
        assert_eq!(
            WorkgroupCount::from_elements(1024, 256),
            Some(WorkgroupCount::new(4, 1, 1)),
        );
    }

    #[test]
    fn rounded_division() {
        assert_eq!(
            WorkgroupCount::from_elements(10000, 256),
            Some(WorkgroupCount::new(40, 1, 1)),
        );
    }

    #[test]
    fn single_element() {
        assert_eq!(
            WorkgroupCount::from_elements(1, 256),
            Some(WorkgroupCount::new(1, 1, 1)),
        );
    }

    #[test]
    fn reject_zero_elements() {
        assert_eq!(WorkgroupCount::from_elements(0, 256), None,);
    }

    #[test]
    fn reject_zero_local_size() {
        assert_eq!(WorkgroupCount::from_elements(100, 0), None,);
    }

    #[test]
    fn two_dimensional_dispatch() {
        assert_eq!(
            WorkgroupCount::from_dimensions([1920, 1080, 1], [16, 16, 1],),
            Some(WorkgroupCount::new(120, 68, 1)),
        );
    }

    #[test]
    fn three_dimensional_dispatch() {
        assert_eq!(
            WorkgroupCount::from_dimensions([128, 128, 128], [8, 8, 8],),
            Some(WorkgroupCount::new(16, 16, 16)),
        );
    }

    #[test]
    fn invalid_workgroup_count() {
        assert!(!WorkgroupCount::new(1, 0, 1).is_valid());
    }

    #[test]
    fn total_workgroup_count() {
        assert_eq!(WorkgroupCount::new(4, 8, 16).total(), 512,);
    }

    #[test]
    fn maximum_element_count() {
        assert_eq!(
            WorkgroupCount::from_elements(u32::MAX, 2),
            Some(WorkgroupCount::new(2147483648, 1, 1)),
        );
    }
}
