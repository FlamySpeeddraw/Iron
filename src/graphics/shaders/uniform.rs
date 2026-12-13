use glow::HasContext;

use super::UniformType;


#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UniformValue {
    Bool(bool),
    Int(i32),
    UInt(u32),
    Float(f32),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Mat2([f32; 4]),
    Mat3([f32; 9]),
    Mat4([f32; 16])
}


impl UniformValue {
    pub(crate) fn upload(&self, gl: &glow::Context, location: &glow::NativeUniformLocation) {
        let location = Some(location);

        unsafe {
            match self {
                Self::Bool(value) => {
                    gl.uniform_1_i32(location, i32::from(*value));
                }
                
                Self::Int(value) => {
                    gl.uniform_1_i32(location, *value);
                },
                
                Self::UInt(value) => {
                    gl.uniform_1_u32(location, *value);
                },
                
                Self::Float(value) => {
                    gl.uniform_1_f32(location, *value);
                },
                
                Self::Vec2(value) => {
                    gl.uniform_2_f32(location, value[0], value[1]);
                },
                
                Self::Vec3(value) => {
                    gl.uniform_3_f32(location, value[0], value[1], value[2]);
                },
                
                Self::Vec4(value) => {
                    gl.uniform_4_f32(location, value[0], value[1], value[2], value[3]);
                },
                
                Self::Mat2(value) => {
                    gl.uniform_matrix_2_f32_slice(location, false, value);
                },
                
                Self::Mat3(value) => {
                    gl.uniform_matrix_3_f32_slice(location, false, value);
                },
                
                Self::Mat4(value) => {
                    gl.uniform_matrix_4_f32_slice(location, false, value);
                },
            }
        }
    }


    pub fn uniform_type(&self) -> UniformType {
        match self {
            Self::Bool(_) => UniformType::Bool,

            Self::Int(_) => UniformType::Int,
            Self::UInt(_) => UniformType::UInt,
            Self::Float(_) => UniformType::Float,

            Self::Vec2(_) => UniformType::Vec2,
            Self::Vec3(_) => UniformType::Vec3,
            Self::Vec4(_) => UniformType::Vec4,

            Self::Mat2(_) => UniformType::Mat2,
            Self::Mat3(_) => UniformType::Mat3,
            Self::Mat4(_) => UniformType::Mat4
        }
    }


    pub(crate) fn same_bits(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Bool(a), Self::Bool(b)) => a == b,

            (Self::Int(a), Self::Int(b)) => a == b,

            (Self::UInt(a), Self::UInt(b)) => a == b,

            (Self::Float(a), Self::Float(b)) => {
                a.to_bits() == b.to_bits()
            }

            (Self::Vec2(a), Self::Vec2(b)) => {
                Self::float_slices_equal(a, b)
            }

            (Self::Vec3(a), Self::Vec3(b)) => {
                Self::float_slices_equal(a, b)
            }

            (Self::Vec4(a), Self::Vec4(b)) => {
                Self::float_slices_equal(a, b)
            }

            (Self::Mat2(a), Self::Mat2(b)) => {
                Self::float_slices_equal(a, b)
            }

            (Self::Mat3(a), Self::Mat3(b)) => {
                Self::float_slices_equal(a, b)
            }

            (Self::Mat4(a), Self::Mat4(b)) => {
                Self::float_slices_equal(a, b)
            }

            _ => false,
        }
    }


    fn float_slices_equal(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| a.to_bits() == b.to_bits())
    }
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn scalar_uniform_type() {
        assert_eq!(UniformValue::Float(1.0).uniform_type(), UniformType::Float);
    }


    #[test]
    fn vector_uniform_type() {
        assert_eq!(UniformValue::Vec3([1.0, 2.0, 3.0]).uniform_type(), UniformType::Vec3);
    }


    #[test]
    fn matrix_uniform_type() {
        assert_eq!(UniformValue::Mat4([0.0; 16]).uniform_type(), UniformType::Mat4);
    }


    #[test]
    fn identical_float_values() {
        let a = UniformValue::Float(1.0);
        let b = UniformValue::Float(1.0);

        assert!(a.same_bits(&b));
    }


    #[test]
    fn different_float_values() {
        let a = UniformValue::Float(1.0);
        let b = UniformValue::Float(1.00001);

        assert!(!a.same_bits(&b));
    }


    #[test]
    fn signed_zero_values() {
        let a = UniformValue::Float(0.0);
        let b = UniformValue::Float(-0.0);

        assert!(!a.same_bits(&b));
    }


    #[test]
    fn identical_nan_values() {
        let a = UniformValue::Float(f32::NAN);
        let b = UniformValue::Float(f32::NAN);

        assert!(a.same_bits(&b));
    }


    #[test]
    fn different_nan_values() {
        let a = UniformValue::Float(f32::from_bits(0x7FC00001));
        let b = UniformValue::Float(f32::from_bits(0x7FC00002));

        assert!(!a.same_bits(&b));
    }


    #[test]
    fn identical_vectors() {
        let a = UniformValue::Vec3([1.0, 2.0, 3.0]);
        let b = UniformValue::Vec3([1.0, 2.0, 3.0]);

        assert!(a.same_bits(&b));
    }


    #[test]
    fn different_vectors() {
        let a = UniformValue::Vec3([1.0, 2.0, 3.0]);
        let b = UniformValue::Vec3([1.0, 2.0, 4.0]);

        assert!(!a.same_bits(&b));
    }


    #[test]
    fn identical_matrices() {
        let a = UniformValue::Mat4([1.0; 16]);
        let b = UniformValue::Mat4([1.0; 16]);

        assert!(a.same_bits(&b));
    }


    #[test]
    fn different_matrices() {
        let a = UniformValue::Mat4([1.0; 16]);

        let mut matrix = [1.0; 16];
        matrix[15] = 2.0;

        let b = UniformValue::Mat4(matrix);

        assert!(!a.same_bits(&b));
    }


    #[test]
    fn different_uniform_types() {
        let a = UniformValue::Int(1);
        let b = UniformValue::Float(1.0);

        assert!(!a.same_bits(&b));
    }
    

    #[test]
    fn vector_and_matrix_are_different() {
        let a = UniformValue::Vec4([1.0; 4]);
        let b = UniformValue::Mat2([1.0; 4]);

        assert!(!a.same_bits(&b));
    }
}