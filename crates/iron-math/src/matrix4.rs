use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign},
};

use super::{Matrix3, Vector3, Vector4};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix4 {
    pub x_axis: Vector4,
    pub y_axis: Vector4,
    pub z_axis: Vector4,
    pub w_axis: Vector4,
}

impl Matrix4 {
    pub const ZERO: Self =
        Self::from_cols(Vector4::ZERO, Vector4::ZERO, Vector4::ZERO, Vector4::ZERO);

    pub const IDENTITY: Self = Self::from_cols(
        Vector4::new(1.0, 0.0, 0.0, 0.0),
        Vector4::new(0.0, 1.0, 0.0, 0.0),
        Vector4::new(0.0, 0.0, 1.0, 0.0),
        Vector4::new(0.0, 0.0, 0.0, 1.0),
    );

    pub const fn from_cols(
        x_axis: Vector4,
        y_axis: Vector4,
        z_axis: Vector4,
        w_axis: Vector4,
    ) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        }
    }

    pub const fn from_rows(x: Vector4, y: Vector4, z: Vector4, w: Vector4) -> Self {
        Self::from_cols(
            Vector4::new(x.x, y.x, z.x, w.x),
            Vector4::new(x.y, y.y, z.y, w.y),
            Vector4::new(x.z, y.z, z.z, w.z),
            Vector4::new(x.w, y.w, z.w, w.w),
        )
    }

    pub const fn from_array(values: [f32; 16]) -> Self {
        Self::from_cols(
            Vector4::new(values[0], values[1], values[2], values[3]),
            Vector4::new(values[4], values[5], values[6], values[7]),
            Vector4::new(values[8], values[9], values[10], values[11]),
            Vector4::new(values[12], values[13], values[14], values[15]),
        )
    }

    pub const fn to_array(self) -> [f32; 16] {
        [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.x_axis.w,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.y_axis.w,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
            self.z_axis.w,
            self.w_axis.x,
            self.w_axis.y,
            self.w_axis.z,
            self.w_axis.w,
        ]
    }

    pub const fn from_cols_array(values: [[f32; 4]; 4]) -> Self {
        Self::from_cols(
            Vector4::from_array(values[0]),
            Vector4::from_array(values[1]),
            Vector4::from_array(values[2]),
            Vector4::from_array(values[3]),
        )
    }

    pub const fn to_cols_array(self) -> [[f32; 4]; 4] {
        [
            self.x_axis.to_array(),
            self.y_axis.to_array(),
            self.z_axis.to_array(),
            self.w_axis.to_array(),
        ]
    }

    pub const fn from_matrix3(matrix: Matrix3) -> Self {
        Self::from_cols(
            Vector4::new(matrix.x_axis.x, matrix.x_axis.y, matrix.x_axis.z, 0.0),
            Vector4::new(matrix.y_axis.x, matrix.y_axis.y, matrix.y_axis.z, 0.0),
            Vector4::new(matrix.z_axis.x, matrix.z_axis.y, matrix.z_axis.z, 0.0),
            Vector4::new(0.0, 0.0, 0.0, 1.0),
        )
    }

    pub const fn to_matrix3(self) -> Matrix3 {
        Matrix3::from_cols(
            Vector3::new(self.x_axis.x, self.x_axis.y, self.x_axis.z),
            Vector3::new(self.y_axis.x, self.y_axis.y, self.y_axis.z),
            Vector3::new(self.z_axis.x, self.z_axis.y, self.z_axis.z),
        )
    }

    pub const fn from_diagonal(diagonal: Vector4) -> Self {
        Self::from_cols(
            Vector4::new(diagonal.x, 0.0, 0.0, 0.0),
            Vector4::new(0.0, diagonal.y, 0.0, 0.0),
            Vector4::new(0.0, 0.0, diagonal.z, 0.0),
            Vector4::new(0.0, 0.0, 0.0, diagonal.w),
        )
    }

    pub fn col(self, index: usize) -> Vector4 {
        self[index]
    }

    pub fn row(self, index: usize) -> Vector4 {
        Vector4::new(
            self.x_axis[index],
            self.y_axis[index],
            self.z_axis[index],
            self.w_axis[index],
        )
    }

    pub const fn from_translation(translation: Vector3) -> Self {
        Self::from_cols(
            Vector4::new(1.0, 0.0, 0.0, 0.0),
            Vector4::new(0.0, 1.0, 0.0, 0.0),
            Vector4::new(0.0, 0.0, 1.0, 0.0),
            Vector4::new(translation.x, translation.y, translation.z, 1.0),
        )
    }

    pub const fn from_scale(scale: Vector3) -> Self {
        Self::from_diagonal(Vector4::new(scale.x, scale.y, scale.z, 1.0))
    }

    pub fn from_rotation_x(angle: f32) -> Self {
        Self::from_matrix3(Matrix3::from_rotation_x(angle))
    }

    pub fn from_rotation_y(angle: f32) -> Self {
        Self::from_matrix3(Matrix3::from_rotation_y(angle))
    }

    pub fn from_rotation_z(angle: f32) -> Self {
        Self::from_matrix3(Matrix3::from_rotation_z(angle))
    }

    pub fn from_axis_angle(axis: Vector3, angle: f32) -> Option<Self> {
        Matrix3::from_axis_angle(axis, angle).map(Self::from_matrix3)
    }

    pub fn from_scale_rotation_translation(
        scale: Vector3,
        rotation: Matrix3,
        translation: Vector3,
    ) -> Self {
        let mut matrix = Self::from_matrix3(rotation * Matrix3::from_scale(scale));

        matrix.w_axis = Vector4::new(translation.x, translation.y, translation.z, 1.0);

        matrix
    }

    pub const fn translation(self) -> Vector3 {
        Vector3::new(self.w_axis.x, self.w_axis.y, self.w_axis.z)
    }

    pub fn transform_point_3d(self, point: Vector3) -> Vector3 {
        let result = self * Vector4::new(point.x, point.y, point.z, 1.0);

        Vector3::new(result.x, result.y, result.z)
    }

    pub fn transform_vector_3d(self, vector: Vector3) -> Vector3 {
        let result = self * Vector4::new(vector.x, vector.y, vector.z, 0.0);

        Vector3::new(result.x, result.y, result.z)
    }

    pub fn project_point_3d(self, point: Vector3) -> Option<Vector3> {
        let result = self * Vector4::new(point.x, point.y, point.z, 1.0);

        if !result.is_finite() || result.w == 0.0 {
            return None;
        }

        let projected = Vector3::new(
            result.x / result.w,
            result.y / result.w,
            result.z / result.w,
        );

        projected.is_finite().then_some(projected)
    }

    pub fn perspective(fov_y: f32, aspect_ratio: f32, near: f32, far: f32) -> Option<Self> {
        if !fov_y.is_finite()
            || !aspect_ratio.is_finite()
            || !near.is_finite()
            || !far.is_finite()
            || fov_y <= 0.0
            || fov_y >= std::f32::consts::PI
            || aspect_ratio <= 0.0
            || near <= 0.0
            || far <= near
        {
            return None;
        }

        let f = 1.0 / (f64::from(fov_y) * 0.5).tan();
        let aspect = f64::from(aspect_ratio);
        let near = f64::from(near);
        let far = f64::from(far);
        let depth = near - far;

        let matrix = Self::from_cols(
            Vector4::new((f / aspect) as f32, 0.0, 0.0, 0.0),
            Vector4::new(0.0, f as f32, 0.0, 0.0),
            Vector4::new(0.0, 0.0, ((far + near) / depth) as f32, -1.0),
            Vector4::new(0.0, 0.0, ((2.0 * far * near) / depth) as f32, 0.0),
        );

        if !matrix.is_finite()
            || matrix.x_axis.x == 0.0
            || matrix.y_axis.y == 0.0
            || matrix.w_axis.z == 0.0
        {
            return None;
        }

        Some(matrix)
    }

    pub fn orthographic(
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        near: f32,
        far: f32,
    ) -> Option<Self> {
        if ![left, right, bottom, top, near, far]
            .iter()
            .all(|value| value.is_finite())
            || right <= left
            || top <= bottom
            || far <= near
        {
            return None;
        }

        let [left, right, bottom, top, near, far] =
            [left, right, bottom, top, near, far].map(f64::from);

        let width = right - left;
        let height = top - bottom;
        let depth = far - near;

        let matrix = Self::from_cols(
            Vector4::new((2.0 / width) as f32, 0.0, 0.0, 0.0),
            Vector4::new(0.0, (2.0 / height) as f32, 0.0, 0.0),
            Vector4::new(0.0, 0.0, (-2.0 / depth) as f32, 0.0),
            Vector4::new(
                (-(right + left) / width) as f32,
                (-(top + bottom) / height) as f32,
                (-(far + near) / depth) as f32,
                1.0,
            ),
        );

        if !matrix.is_finite()
            || matrix.x_axis.x == 0.0
            || matrix.y_axis.y == 0.0
            || matrix.z_axis.z == 0.0
        {
            return None;
        }

        Some(matrix)
    }

    pub fn look_at(eye: Vector3, target: Vector3, up: Vector3) -> Option<Self> {
        Self::look_to(eye, target - eye, up)
    }

    pub fn look_to(eye: Vector3, direction: Vector3, up: Vector3) -> Option<Self> {
        if !eye.is_finite() {
            return None;
        }

        let forward = direction.try_normalized()?;
        let up = up.try_normalized()?;

        let right = forward.cross(up).try_normalized()?;
        let up = right.cross(forward).try_normalized()?;

        let matrix = Self::from_rows(
            Vector4::new(right.x, right.y, right.z, -right.dot(eye)),
            Vector4::new(up.x, up.y, up.z, -up.dot(eye)),
            Vector4::new(-forward.x, -forward.y, -forward.z, forward.dot(eye)),
            Vector4::new(0.0, 0.0, 0.0, 1.0),
        );

        matrix.is_finite().then_some(matrix)
    }

    pub fn normal_matrix(self) -> Option<Matrix3> {
        if !self.is_affine() {
            return None;
        }

        Some(self.to_matrix3().try_inverse()?.transpose())
    }

    pub const fn transpose(self) -> Self {
        Self::from_rows(self.x_axis, self.y_axis, self.z_axis, self.w_axis)
    }

    pub fn determinant(self) -> f32 {
        if !self.is_finite() {
            return f32::NAN;
        }

        let mut matrix = self.to_rows_f64();
        let mut determinant = 1.0;

        for col in 0..4 {
            let pivot = Self::pivot_row(&matrix, col);
            let value = matrix[pivot][col];

            if value == 0.0 {
                return 0.0;
            }

            if pivot != col {
                matrix.swap(pivot, col);
                determinant = -determinant;
            }

            determinant *= matrix[col][col];

            let pivot_values = matrix[col];

            for row in matrix.iter_mut().skip(col + 1) {
                let factor = row[col] / pivot_values[col];

                for index in col + 1..4 {
                    row[index] -= factor * pivot_values[index];
                }

                row[col] = 0.0;
            }
        }

        determinant as f32
    }

    pub fn try_inverse(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let mut matrix = self.to_rows_f64();

        let mut inverse = [
            [1.0_f64, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];

        for col in 0..4 {
            let pivot = Self::pivot_row(&matrix, col);

            if matrix[pivot][col] == 0.0 {
                return None;
            }

            matrix.swap(col, pivot);
            inverse.swap(col, pivot);

            let divisor = matrix[col][col];

            for index in 0..4 {
                matrix[col][index] /= divisor;
                inverse[col][index] /= divisor;
            }

            let pivot_matrix = matrix[col];
            let pivot_inverse = inverse[col];

            for row in 0..4 {
                if row == col {
                    continue;
                }

                let factor = matrix[row][col];

                for index in 0..4 {
                    matrix[row][index] -= factor * pivot_matrix[index];

                    inverse[row][index] -= factor * pivot_inverse[index];
                }

                matrix[row][col] = 0.0;
            }
        }

        let result = Self::from_rows(
            Vector4::from_array(inverse[0].map(|v| v as f32)),
            Vector4::from_array(inverse[1].map(|v| v as f32)),
            Vector4::from_array(inverse[2].map(|v| v as f32)),
            Vector4::from_array(inverse[3].map(|v| v as f32)),
        );

        result.is_finite().then_some(result)
    }

    fn to_rows_f64(self) -> [[f64; 4]; 4] {
        [
            self.row(0).to_array().map(f64::from),
            self.row(1).to_array().map(f64::from),
            self.row(2).to_array().map(f64::from),
            self.row(3).to_array().map(f64::from),
        ]
    }

    fn pivot_row(matrix: &[[f64; 4]; 4], col: usize) -> usize {
        let mut pivot = col;

        for row in col + 1..4 {
            if matrix[row][col].abs() > matrix[pivot][col].abs() {
                pivot = row;
            }
        }

        pivot
    }

    pub fn is_affine(self) -> bool {
        self.is_finite()
            && self.x_axis.w == 0.0
            && self.y_axis.w == 0.0
            && self.z_axis.w == 0.0
            && self.w_axis.w == 1.0
    }

    pub fn is_finite(self) -> bool {
        self.x_axis.is_finite()
            && self.y_axis.is_finite()
            && self.z_axis.is_finite()
            && self.w_axis.is_finite()
    }

    pub fn is_nan(self) -> bool {
        self.x_axis.is_nan() || self.y_axis.is_nan() || self.z_axis.is_nan() || self.w_axis.is_nan()
    }

    pub fn approx_eq(self, other: Self, epsilon: f32) -> bool {
        self.x_axis.approx_eq(other.x_axis, epsilon)
            && self.y_axis.approx_eq(other.y_axis, epsilon)
            && self.z_axis.approx_eq(other.z_axis, epsilon)
            && self.w_axis.approx_eq(other.w_axis, epsilon)
    }
}

impl Default for Matrix4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Add for Matrix4 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
            self.w_axis + rhs.w_axis,
        )
    }
}

impl AddAssign for Matrix4 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Matrix4 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
            self.w_axis - rhs.w_axis,
        )
    }
}

impl SubAssign for Matrix4 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<Vector4> for Matrix4 {
    type Output = Vector4;

    fn mul(self, rhs: Vector4) -> Vector4 {
        self.x_axis * rhs.x + self.y_axis * rhs.y + self.z_axis * rhs.z + self.w_axis * rhs.w
    }
}

impl Mul for Matrix4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::from_cols(
            self * rhs.x_axis,
            self * rhs.y_axis,
            self * rhs.z_axis,
            self * rhs.w_axis,
        )
    }
}

impl MulAssign for Matrix4 {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<f32> for Matrix4 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::from_cols(
            self.x_axis * rhs,
            self.y_axis * rhs,
            self.z_axis * rhs,
            self.w_axis * rhs,
        )
    }
}

impl Mul<Matrix4> for f32 {
    type Output = Matrix4;

    fn mul(self, rhs: Matrix4) -> Matrix4 {
        rhs * self
    }
}

impl MulAssign<f32> for Matrix4 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs;
    }
}

impl Div<f32> for Matrix4 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::from_cols(
            self.x_axis / rhs,
            self.y_axis / rhs,
            self.z_axis / rhs,
            self.w_axis / rhs,
        )
    }
}

impl DivAssign<f32> for Matrix4 {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs;
    }
}

impl Neg for Matrix4 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::from_cols(-self.x_axis, -self.y_axis, -self.z_axis, -self.w_axis)
    }
}

impl From<[f32; 16]> for Matrix4 {
    fn from(values: [f32; 16]) -> Self {
        Self::from_array(values)
    }
}

impl From<Matrix4> for [f32; 16] {
    fn from(matrix: Matrix4) -> Self {
        matrix.to_array()
    }
}

impl From<Matrix3> for Matrix4 {
    fn from(matrix: Matrix3) -> Self {
        Self::from_matrix3(matrix)
    }
}

impl Index<usize> for Matrix4 {
    type Output = Vector4;

    fn index(&self, index: usize) -> &Vector4 {
        match index {
            0 => &self.x_axis,
            1 => &self.y_axis,
            2 => &self.z_axis,
            3 => &self.w_axis,
            _ => panic!("Matrix4 column out of bounds: {index}"),
        }
    }
}

impl IndexMut<usize> for Matrix4 {
    fn index_mut(&mut self, index: usize) -> &mut Vector4 {
        match index {
            0 => &mut self.x_axis,
            1 => &mut self.y_axis,
            2 => &mut self.z_axis,
            3 => &mut self.w_axis,
            _ => panic!("Matrix4 column out of bounds: {index}"),
        }
    }
}

impl fmt::Display for Matrix4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}, {}, {}, {}]\n[{}, {}, {}, {}]\n[{}, {}, {}, {}]\n[{}, {}, {}, {}]",
            self.x_axis.x,
            self.y_axis.x,
            self.z_axis.x,
            self.w_axis.x,
            self.x_axis.y,
            self.y_axis.y,
            self.z_axis.y,
            self.w_axis.y,
            self.x_axis.z,
            self.y_axis.z,
            self.z_axis.z,
            self.w_axis.z,
            self.x_axis.w,
            self.y_axis.w,
            self.z_axis.w,
            self.w_axis.w,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    const EPSILON: f32 = 1e-5;

    fn sample() -> Matrix4 {
        Matrix4::from_rows(
            Vector4::new(1.0, 2.0, 3.0, 4.0),
            Vector4::new(0.0, 1.0, 4.0, 2.0),
            Vector4::new(5.0, 6.0, 0.0, 3.0),
            Vector4::new(0.0, 0.0, 0.0, 1.0),
        )
    }

    #[test]
    fn default_is_identity() {
        assert_eq!(Matrix4::default(), Matrix4::IDENTITY);
    }

    #[test]
    fn zero_matrix() {
        assert_eq!(Matrix4::ZERO.to_array(), [0.0; 16]);
    }

    #[test]
    fn column_major_storage() {
        assert_eq!(
            sample().to_array(),
            [
                1.0, 0.0, 5.0, 0.0, 2.0, 1.0, 6.0, 0.0, 3.0, 4.0, 0.0, 0.0, 4.0, 2.0, 3.0, 1.0,
            ],
        );
    }

    #[test]
    fn array_round_trip() {
        let matrix = sample();

        assert_eq!(Matrix4::from_array(matrix.to_array()), matrix,);
    }

    #[test]
    fn cols_array_round_trip() {
        let matrix = sample();

        assert_eq!(Matrix4::from_cols_array(matrix.to_cols_array()), matrix,);
    }

    #[test]
    fn array_traits() {
        let matrix = sample();
        let values: [f32; 16] = matrix.into();

        assert_eq!(Matrix4::from(values), matrix);
    }

    #[test]
    fn matrix3_conversion() {
        let matrix = Matrix3::from_rotation_y(0.75);

        assert_eq!(Matrix4::from_matrix3(matrix).to_matrix3(), matrix,);
    }

    #[test]
    fn matrix3_identity_conversion() {
        assert_eq!(Matrix4::from(Matrix3::IDENTITY), Matrix4::IDENTITY,);
    }

    #[test]
    fn row_and_column_access() {
        let matrix = sample();

        assert_eq!(matrix.row(0), Vector4::new(1.0, 2.0, 3.0, 4.0),);

        assert_eq!(matrix.col(0), Vector4::new(1.0, 0.0, 5.0, 0.0),);
    }

    #[test]
    fn indexing() {
        let mut matrix = Matrix4::IDENTITY;

        matrix[3][0] = 5.0;

        assert_eq!(matrix.w_axis.x, 5.0);
    }

    #[test]
    #[should_panic(expected = "Matrix4 column out of bounds")]
    fn invalid_column_index() {
        let _ = Matrix4::IDENTITY[4];
    }

    #[test]
    fn identity_vector_multiplication() {
        let vector = Vector4::new(1.0, 2.0, 3.0, 1.0);

        assert_eq!(Matrix4::IDENTITY * vector, vector);
    }

    #[test]
    fn matrix_vector_multiplication() {
        let vector = Vector4::new(1.0, 2.0, 3.0, 1.0);

        assert_eq!(sample() * vector, Vector4::new(18.0, 16.0, 20.0, 1.0),);
    }

    #[test]
    fn identity_matrix_multiplication() {
        let matrix = sample();

        assert_eq!(matrix * Matrix4::IDENTITY, matrix);
        assert_eq!(Matrix4::IDENTITY * matrix, matrix);
    }

    #[test]
    fn zero_matrix_multiplication() {
        let matrix = sample();

        assert_eq!(matrix * Matrix4::ZERO, Matrix4::ZERO);
        assert_eq!(Matrix4::ZERO * matrix, Matrix4::ZERO);
    }

    #[test]
    fn addition_and_subtraction() {
        let matrix = sample();

        assert_eq!(matrix + Matrix4::ZERO, matrix);
        assert_eq!(matrix - matrix, Matrix4::ZERO);
    }

    #[test]
    fn scalar_operations() {
        let matrix = sample();

        assert_eq!(matrix * 2.0, 2.0 * matrix);
        assert_eq!((matrix * 2.0) / 2.0, matrix);
        assert_eq!(matrix + (-matrix), Matrix4::ZERO);
    }

    #[test]
    fn assignment_operations() {
        let mut matrix = Matrix4::IDENTITY;

        matrix += Matrix4::IDENTITY;
        matrix *= 3.0;
        matrix -= Matrix4::IDENTITY;
        matrix /= 5.0;
        matrix *= Matrix4::IDENTITY;

        assert_eq!(matrix, Matrix4::IDENTITY);
    }

    #[test]
    fn translation() {
        let translation = Vector3::new(3.0, 4.0, 5.0);
        let matrix = Matrix4::from_translation(translation);

        assert_eq!(matrix.translation(), translation);

        assert_eq!(
            matrix.transform_point_3d(Vector3::ONE),
            Vector3::new(4.0, 5.0, 6.0),
        );
    }

    #[test]
    fn translation_does_not_affect_directions() {
        let matrix = Matrix4::from_translation(Vector3::new(3.0, 4.0, 5.0));

        assert_eq!(matrix.transform_vector_3d(Vector3::ONE), Vector3::ONE,);
    }

    #[test]
    fn scaling() {
        let matrix = Matrix4::from_scale(Vector3::new(2.0, 3.0, 4.0));

        assert_eq!(
            matrix.transform_point_3d(Vector3::new(1.0, 2.0, 3.0),),
            Vector3::new(2.0, 6.0, 12.0),
        );
    }

    #[test]
    fn rotation_x() {
        let result = Matrix4::from_rotation_x(FRAC_PI_2).transform_vector_3d(Vector3::Y);

        assert!(result.approx_eq(Vector3::Z, EPSILON));
    }

    #[test]
    fn rotation_y() {
        let result = Matrix4::from_rotation_y(FRAC_PI_2).transform_vector_3d(Vector3::Z);

        assert!(result.approx_eq(Vector3::X, EPSILON));
    }

    #[test]
    fn rotation_z() {
        let result = Matrix4::from_rotation_z(FRAC_PI_2).transform_vector_3d(Vector3::X);

        assert!(result.approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn axis_angle_rotation() {
        let matrix = Matrix4::from_axis_angle(Vector3::Z, FRAC_PI_2).unwrap();

        assert!(matrix.approx_eq(Matrix4::from_rotation_z(FRAC_PI_2), EPSILON,));
    }

    #[test]
    fn invalid_axis_angle() {
        assert!(Matrix4::from_axis_angle(Vector3::ZERO, 1.0).is_none());
    }

    #[test]
    fn transformation_order() {
        let translation = Matrix4::from_translation(Vector3::new(3.0, 0.0, 0.0));

        let scale = Matrix4::from_scale(Vector3::splat(2.0));

        assert_eq!(
            (translation * scale).transform_point_3d(Vector3::X),
            Vector3::new(5.0, 0.0, 0.0),
        );

        assert_eq!(
            (scale * translation).transform_point_3d(Vector3::X),
            Vector3::new(8.0, 0.0, 0.0),
        );
    }

    #[test]
    fn trs_composition() {
        let scale = Vector3::new(2.0, 3.0, 4.0);
        let rotation = Matrix3::from_rotation_y(0.75);
        let translation = Vector3::new(5.0, 6.0, 7.0);

        let expected = Matrix4::from_translation(translation)
            * Matrix4::from_matrix3(rotation)
            * Matrix4::from_scale(scale);

        let result = Matrix4::from_scale_rotation_translation(scale, rotation, translation);

        assert!(result.approx_eq(expected, EPSILON));
    }

    #[test]
    fn affine_validation() {
        assert!(Matrix4::IDENTITY.is_affine());
        assert!(sample().is_affine());
        assert!(!Matrix4::ZERO.is_affine());

        assert!(
            !Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0)
                .unwrap()
                .is_affine()
        );
    }

    #[test]
    fn transpose() {
        let matrix = sample();
        let transposed = matrix.transpose();

        assert_eq!(transposed.row(0), matrix.col(0));
        assert_eq!(transposed.col(0), matrix.row(0));
        assert_eq!(transposed.transpose(), matrix);
    }

    #[test]
    fn identity_determinant() {
        assert_eq!(Matrix4::IDENTITY.determinant(), 1.0);
    }

    #[test]
    fn zero_determinant() {
        assert_eq!(Matrix4::ZERO.determinant(), 0.0);
    }

    #[test]
    fn general_determinant() {
        assert!((sample().determinant() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn scale_determinant() {
        let matrix = Matrix4::from_scale(Vector3::new(2.0, 3.0, 4.0));

        assert_eq!(matrix.determinant(), 24.0);
    }

    #[test]
    fn negative_determinant() {
        let matrix = Matrix4::from_scale(Vector3::new(-2.0, 3.0, 4.0));

        assert_eq!(matrix.determinant(), -24.0);
    }

    #[test]
    fn identity_inverse() {
        assert_eq!(Matrix4::IDENTITY.try_inverse(), Some(Matrix4::IDENTITY),);
    }

    #[test]
    fn translation_inverse() {
        let translation = Vector3::new(3.0, 4.0, 5.0);

        let matrix = Matrix4::from_translation(translation);

        assert_eq!(
            matrix.try_inverse(),
            Some(Matrix4::from_translation(-translation)),
        );
    }

    #[test]
    fn general_inverse() {
        let matrix = sample();
        let inverse = matrix.try_inverse().unwrap();

        assert!((matrix * inverse).approx_eq(Matrix4::IDENTITY, EPSILON));

        assert!((inverse * matrix).approx_eq(Matrix4::IDENTITY, EPSILON));
    }

    #[test]
    fn singular_inverse() {
        assert!(Matrix4::ZERO.try_inverse().is_none());

        assert!(
            Matrix4::from_scale(Vector3::new(1.0, 0.0, 1.0))
                .try_inverse()
                .is_none()
        );
    }

    #[test]
    fn non_finite_inverse() {
        let matrix = Matrix4::from_scale(Vector3::splat(f32::INFINITY));

        assert!(matrix.try_inverse().is_none());
    }

    #[test]
    fn small_scale_inverse() {
        let matrix = Matrix4::from_scale(Vector3::splat(1e-20));
        let inverse = matrix.try_inverse().unwrap();

        assert!((matrix * inverse).approx_eq(Matrix4::IDENTITY, EPSILON));
    }

    #[test]
    fn large_scale_inverse() {
        let matrix = Matrix4::from_scale(Vector3::splat(1e20));
        let inverse = matrix.try_inverse().unwrap();

        assert!((matrix * inverse).approx_eq(Matrix4::IDENTITY, EPSILON));
    }

    #[test]
    fn inverse_overflow() {
        let matrix = Matrix4::from_scale(Vector3::splat(f32::from_bits(1)));

        assert!(matrix.try_inverse().is_none());
    }

    #[test]
    fn rotation_inverse() {
        let matrix = Matrix4::from_rotation_y(0.75);

        assert!(
            matrix
                .try_inverse()
                .unwrap()
                .approx_eq(matrix.transpose(), EPSILON)
        );
    }

    #[test]
    fn perspective_near_plane() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0).unwrap();

        let point = matrix
            .project_point_3d(Vector3::new(0.0, 0.0, -0.1))
            .unwrap();

        assert!(point.approx_eq(Vector3::new(0.0, 0.0, -1.0), EPSILON,));
    }

    #[test]
    fn perspective_far_plane() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0).unwrap();

        let point = matrix
            .project_point_3d(Vector3::new(0.0, 0.0, -100.0))
            .unwrap();

        assert!(point.approx_eq(Vector3::new(0.0, 0.0, 1.0), EPSILON,));
    }

    #[test]
    fn perspective_frustum_corner() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 2.0, 1.0, 100.0).unwrap();

        let point = matrix
            .project_point_3d(Vector3::new(2.0, 1.0, -1.0))
            .unwrap();

        assert!(point.approx_eq(Vector3::new(1.0, 1.0, -1.0), EPSILON,));
    }

    #[test]
    fn invalid_perspective() {
        assert!(Matrix4::perspective(0.0, 1.0, 0.1, 100.0).is_none());

        assert!(Matrix4::perspective(FRAC_PI_2, 0.0, 0.1, 100.0).is_none());

        assert!(Matrix4::perspective(FRAC_PI_2, 1.0, 0.0, 100.0).is_none());

        assert!(Matrix4::perspective(FRAC_PI_2, 1.0, 10.0, 1.0).is_none());
    }

    #[test]
    fn perspective_inverse() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 1.5, 0.1, 100.0).unwrap();

        let inverse = matrix.try_inverse().unwrap();

        assert!((matrix * inverse).approx_eq(Matrix4::IDENTITY, EPSILON));
    }

    #[test]
    fn invalid_projection_point() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0).unwrap();

        assert!(matrix.project_point_3d(Vector3::ZERO).is_none());
    }

    #[test]
    fn orthographic_near_corner() {
        let matrix = Matrix4::orthographic(-2.0, 2.0, -3.0, 3.0, 1.0, 10.0).unwrap();

        let point = matrix
            .project_point_3d(Vector3::new(-2.0, -3.0, -1.0))
            .unwrap();

        assert!(point.approx_eq(Vector3::new(-1.0, -1.0, -1.0), EPSILON,));
    }

    #[test]
    fn orthographic_far_corner() {
        let matrix = Matrix4::orthographic(-2.0, 2.0, -3.0, 3.0, 1.0, 10.0).unwrap();

        let point = matrix
            .project_point_3d(Vector3::new(2.0, 3.0, -10.0))
            .unwrap();

        assert!(point.approx_eq(Vector3::ONE, EPSILON));
    }

    #[test]
    fn invalid_orthographic() {
        assert!(Matrix4::orthographic(0.0, 0.0, -1.0, 1.0, 0.1, 100.0,).is_none());

        assert!(Matrix4::orthographic(-1.0, 1.0, -1.0, 1.0, 10.0, 1.0,).is_none());
    }

    #[test]
    fn look_at_identity() {
        let matrix = Matrix4::look_at(Vector3::ZERO, -Vector3::Z, Vector3::Y).unwrap();

        assert!(matrix.approx_eq(Matrix4::IDENTITY, EPSILON));
    }

    #[test]
    fn look_at_camera_position() {
        let eye = Vector3::new(0.0, 0.0, 5.0);

        let matrix = Matrix4::look_at(eye, Vector3::ZERO, Vector3::Y).unwrap();

        assert!(
            matrix
                .transform_point_3d(eye)
                .approx_eq(Vector3::ZERO, EPSILON)
        );

        assert!(
            matrix
                .transform_point_3d(Vector3::ZERO)
                .approx_eq(Vector3::new(0.0, 0.0, -5.0), EPSILON,)
        );
    }

    #[test]
    fn arbitrary_camera_position() {
        let eye = Vector3::new(3.0, 4.0, 5.0);

        let matrix = Matrix4::look_at(eye, Vector3::ZERO, Vector3::Y).unwrap();

        assert!(
            matrix
                .transform_point_3d(eye)
                .approx_eq(Vector3::ZERO, EPSILON)
        );

        assert!(
            matrix
                .transform_point_3d(Vector3::ZERO)
                .approx_eq(Vector3::new(0.0, 0.0, -eye.length()), EPSILON,)
        );
    }

    #[test]
    fn look_to_matches_look_at() {
        let eye = Vector3::new(3.0, 4.0, 5.0);
        let target = Vector3::new(1.0, 2.0, 3.0);

        assert_eq!(
            Matrix4::look_to(eye, target - eye, Vector3::Y),
            Matrix4::look_at(eye, target, Vector3::Y),
        );
    }

    #[test]
    fn invalid_look_at() {
        assert!(Matrix4::look_at(Vector3::ZERO, Vector3::ZERO, Vector3::Y,).is_none());

        assert!(Matrix4::look_at(Vector3::ZERO, Vector3::Y, Vector3::Y,).is_none());

        assert!(Matrix4::look_at(Vector3::ZERO, -Vector3::Z, Vector3::ZERO,).is_none());
    }

    #[test]
    fn normal_matrix() {
        let model = Matrix4::from_translation(Vector3::ONE)
            * Matrix4::from_scale(Vector3::new(2.0, 3.0, 4.0));

        let expected = Matrix3::from_scale(Vector3::new(0.5, 1.0 / 3.0, 0.25));

        assert!(model.normal_matrix().unwrap().approx_eq(expected, EPSILON));
    }

    #[test]
    fn singular_normal_matrix() {
        let model = Matrix4::from_scale(Vector3::new(1.0, 0.0, 1.0));

        assert!(model.normal_matrix().is_none());
    }

    #[test]
    fn non_affine_normal_matrix() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0).unwrap();

        assert!(matrix.normal_matrix().is_none());
    }

    #[test]
    fn model_view_projection() {
        let model = Matrix4::from_translation(Vector3::new(0.0, 0.0, -5.0));

        let view = Matrix4::IDENTITY;

        let projection = Matrix4::perspective(FRAC_PI_2, 1.0, 1.0, 10.0).unwrap();

        let result = (projection * view * model)
            .project_point_3d(Vector3::ZERO)
            .unwrap();

        assert!(result.approx_eq(Vector3::new(0.0, 0.0, 7.0 / 9.0), EPSILON,));
    }

    #[test]
    fn validation() {
        assert!(Matrix4::IDENTITY.is_finite());

        let matrix = Matrix4::from_scale(Vector3::splat(f32::NAN));

        assert!(matrix.is_nan());
        assert!(!matrix.is_finite());
    }

    #[test]
    fn approximate_equality() {
        let matrix = Matrix4::IDENTITY;

        assert!(matrix.approx_eq(matrix, EPSILON));
        assert!(!matrix.approx_eq(Matrix4::ZERO, EPSILON));
        assert!(!matrix.approx_eq(matrix, -1.0));
    }

    #[test]
    fn display() {
        assert_eq!(
            Matrix4::IDENTITY.to_string(),
            "[1, 0, 0, 0]\n[0, 1, 0, 0]\n[0, 0, 1, 0]\n[0, 0, 0, 1]",
        );
    }
}
