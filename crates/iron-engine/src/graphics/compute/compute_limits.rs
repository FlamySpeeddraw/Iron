use glow::HasContext;

use super::WorkgroupCount;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputeLimits {
    pub max_workgroup_count: [u32; 3],
    pub max_workgroup_size: [u32; 3],
    pub max_workgroup_invocations: u32,
    pub max_shared_memory_size: u32,
}

impl ComputeLimits {
    pub(crate) fn query(gl: &glow::Context) -> Self {
        let mut max_workgroup_count = [0; 3];
        let mut max_workgroup_size = [0; 3];

        unsafe {
            for axis in 0..3 {
                max_workgroup_count[axis] = gl
                    .get_parameter_indexed_i32(glow::MAX_COMPUTE_WORK_GROUP_COUNT, axis as u32)
                    .max(0) as u32;

                max_workgroup_size[axis] = gl
                    .get_parameter_indexed_i32(glow::MAX_COMPUTE_WORK_GROUP_SIZE, axis as u32)
                    .max(0) as u32;
            }

            Self {
                max_workgroup_count,
                max_workgroup_size,
                max_workgroup_invocations: gl
                    .get_parameter_i32(glow::MAX_COMPUTE_WORK_GROUP_INVOCATIONS)
                    .max(0) as u32,
                max_shared_memory_size: gl
                    .get_parameter_i32(glow::MAX_COMPUTE_SHARED_MEMORY_SIZE)
                    .max(0) as u32,
            }
        }
    }

    pub fn supports_dispatch(&self, groups: WorkgroupCount) -> bool {
        groups.is_valid()
            && groups.x <= self.max_workgroup_count[0]
            && groups.y <= self.max_workgroup_count[1]
            && groups.z <= self.max_workgroup_count[2]
    }

    pub fn supports_local_size(&self, size: [u32; 3]) -> bool {
        if size.contains(&0) {
            return false;
        }

        if size
            .iter()
            .zip(self.max_workgroup_size)
            .any(|(&size, maximum)| size > maximum)
        {
            return false;
        }

        let total = size[0] as u128 * size[1] as u128 * size[2] as u128;

        total <= self.max_workgroup_invocations as u128
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> ComputeLimits {
        ComputeLimits {
            max_workgroup_count: [65535; 3],
            max_workgroup_size: [1024, 1024, 64],
            max_workgroup_invocations: 1024,
            max_shared_memory_size: 32768,
        }
    }

    #[test]
    fn valid_dispatch() {
        assert!(limits().supports_dispatch(WorkgroupCount::new(40, 1, 1),),);
    }

    #[test]
    fn reject_excessive_dispatch() {
        assert!(!limits().supports_dispatch(WorkgroupCount::new(65536, 1, 1),),);
    }

    #[test]
    fn valid_local_size() {
        assert!(limits().supports_local_size([256, 1, 1]));
    }

    #[test]
    fn valid_two_dimensional_local_size() {
        assert!(limits().supports_local_size([16, 16, 1]));
    }

    #[test]
    fn reject_excessive_invocations() {
        assert!(!limits().supports_local_size([64, 64, 1]));
    }

    #[test]
    fn reject_excessive_axis_size() {
        assert!(!limits().supports_local_size([1, 1, 65]));
    }

    #[test]
    fn reject_zero_local_size() {
        assert!(!limits().supports_local_size([0, 1, 1]));
    }
}
