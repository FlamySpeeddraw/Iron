use glow::HasContext;

use crate::UniformType;


pub(crate) enum UniformArray<'a> {
    Bool(&'a [bool]),
    Int(&'a [i32]),
    UInt(&'a [u32]),
    Float(&'a [f32]),
    Vec2(&'a [[f32; 2]]),
    Vec3(&'a [[f32; 3]]),
    Vec4(&'a [[f32; 4]]),
    Mat2(&'a [[f32; 4]]),
    Mat3(&'a [[f32; 9]]),
    Mat4(&'a [[f32; 16]])
}


impl UniformArray<'_> {
    pub(crate) fn uniform_type(&self) -> UniformType {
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


    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Bool(values) => values.len(),

            Self::Int(values) => values.len(),
            Self::UInt(values) => values.len(),
            Self::Float(values) => values.len(),

            Self::Vec2(values) => values.len(),
            Self::Vec3(values) => values.len(),
            Self::Vec4(values) => values.len(),

            Self::Mat2(values) => values.len(),
            Self::Mat3(values) => values.len(),
            Self::Mat4(values) => values.len()
        }
    }


    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }


    pub(crate) fn upload(&self, gl: &glow::Context, location: &glow::NativeUniformLocation) {
        let location = Some(location);

        unsafe {
            match self {
                Self::Bool(values) => {
                    let integers: Vec<i32> = values.iter().map(|&value| i32::from(value)).collect();

                    gl.uniform_1_i32_slice(location, &integers);
                }

                Self::Int(values) => {
                    gl.uniform_1_i32_slice(location, values);
                }

                Self::UInt(values) => {
                    gl.uniform_1_u32_slice(location, values);
                }

                Self::Float(values) => {
                    gl.uniform_1_f32_slice(location, values);
                }

                Self::Vec2(values) => {
                    gl.uniform_2_f32_slice(location, values.as_flattened());
                }

                Self::Vec3(values) => {
                    gl.uniform_3_f32_slice(location, values.as_flattened());
                }

                Self::Vec4(values) => {
                    gl.uniform_4_f32_slice(location, values.as_flattened());
                }

                Self::Mat2(values) => {
                    gl.uniform_matrix_2_f32_slice(location, false, values.as_flattened());
                }

                Self::Mat3(values) => {
                    gl.uniform_matrix_3_f32_slice(location, false, values.as_flattened());
                }

                Self::Mat4(values) => {
                    gl.uniform_matrix_4_f32_slice(location, false, values.as_flattened());
                }
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_array_type() {
        let array = UniformArray::Float(&[1.0, 2.0]);

        assert_eq!(array.uniform_type(), UniformType::Float);
    }

    #[test]
    fn vector_array_length() {
        let array = UniformArray::Vec3(&[
            [1.0, 2.0, 3.0],
            [4.0, 5.0, 6.0],
        ]);

        assert_eq!(array.len(), 2);
    }

    #[test]
    fn matrix_array_length() {
        let array = UniformArray::Mat4(&[
            [0.0; 16],
            [1.0; 16],
        ]);

        assert_eq!(array.len(), 2);
    }

    #[test]
    fn empty_array() {
        let array = UniformArray::Float(&[]);

        assert!(array.is_empty());
    }

    #[test]
    fn non_empty_array() {
        let array = UniformArray::Int(&[1]);

        assert!(!array.is_empty());
    }
}