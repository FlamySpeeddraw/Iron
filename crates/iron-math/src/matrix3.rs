use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign},
};

use super::{Vector2, Vector3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix3 {
    pub x_axis: Vector3,
    pub y_axis: Vector3,
    pub z_axis: Vector3,
}

impl Matrix3 {
    pub const ZERO: Self = Self::from_cols(Vector3::ZERO, Vector3::ZERO, Vector3::ZERO);

    pub const IDENTITY: Self = Self::from_cols(Vector3::X, Vector3::Y, Vector3::Z);

    pub const fn from_cols(x_axis: Vector3, y_axis: Vector3, z_axis: Vector3) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
        }
    }

    pub const fn from_rows(x: Vector3, y: Vector3, z: Vector3) -> Self {
        Self::from_cols(
            Vector3::new(x.x, y.x, z.x),
            Vector3::new(x.y, y.y, z.y),
            Vector3::new(x.z, y.z, z.z),
        )
    }

    pub const fn from_array(values: [f32; 9]) -> Self {
        Self::from_cols(
            Vector3::new(values[0], values[1], values[2]),
            Vector3::new(values[3], values[4], values[5]),
            Vector3::new(values[6], values[7], values[8]),
        )
    }

    pub const fn to_array(self) -> [f32; 9] {
        [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
        ]
    }

    pub const fn from_cols_array(values: [[f32; 3]; 3]) -> Self {
        Self::from_cols(
            Vector3::from_array(values[0]),
            Vector3::from_array(values[1]),
            Vector3::from_array(values[2]),
        )
    }

    pub const fn to_cols_array(self) -> [[f32; 3]; 3] {
        [
            self.x_axis.to_array(),
            self.y_axis.to_array(),
            self.z_axis.to_array(),
        ]
    }

    pub const fn from_diagonal(diagonal: Vector3) -> Self {
        Self::from_cols(
            Vector3::new(diagonal.x, 0.0, 0.0),
            Vector3::new(0.0, diagonal.y, 0.0),
            Vector3::new(0.0, 0.0, diagonal.z),
        )
    }

    pub fn col(self, index: usize) -> Vector3 {
        self[index]
    }

    pub fn row(self, index: usize) -> Vector3 {
        Vector3::new(self.x_axis[index], self.y_axis[index], self.z_axis[index])
    }

    pub const fn from_scale(scale: Vector3) -> Self {
        Self::from_diagonal(scale)
    }

    pub fn from_rotation_x(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();

        Self::from_cols(
            Vector3::X,
            Vector3::new(0.0, c, s),
            Vector3::new(0.0, -s, c),
        )
    }

    pub fn from_rotation_y(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();

        Self::from_cols(
            Vector3::new(c, 0.0, -s),
            Vector3::Y,
            Vector3::new(s, 0.0, c),
        )
    }

    pub fn from_rotation_z(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();

        Self::from_cols(
            Vector3::new(c, s, 0.0),
            Vector3::new(-s, c, 0.0),
            Vector3::Z,
        )
    }

    pub fn from_axis_angle(axis: Vector3, angle: f32) -> Option<Self> {
        if !angle.is_finite() {
            return None;
        }

        let axis = axis.try_normalized()?;

        let x = axis.x;
        let y = axis.y;
        let z = axis.z;

        let (s, c) = angle.sin_cos();
        let t = 1.0 - c;

        Some(Self::from_cols(
            Vector3::new(t * x * x + c, t * x * y + s * z, t * x * z - s * y),
            Vector3::new(t * x * y - s * z, t * y * y + c, t * y * z + s * x),
            Vector3::new(t * x * z + s * y, t * y * z - s * x, t * z * z + c),
        ))
    }

    pub const fn from_translation_2d(translation: Vector2) -> Self {
        Self::from_cols(
            Vector3::X,
            Vector3::Y,
            Vector3::new(translation.x, translation.y, 1.0),
        )
    }

    pub const fn from_scale_2d(scale: Vector2) -> Self {
        Self::from_diagonal(Vector3::new(scale.x, scale.y, 1.0))
    }

    pub fn from_rotation_2d(angle: f32) -> Self {
        Self::from_rotation_z(angle)
    }

    pub fn transform_point_2d(self, point: Vector2) -> Vector2 {
        let result = self * Vector3::new(point.x, point.y, 1.0);

        Vector2::new(result.x, result.y)
    }

    pub fn transform_vector_2d(self, vector: Vector2) -> Vector2 {
        let result = self * Vector3::new(vector.x, vector.y, 0.0);

        Vector2::new(result.x, result.y)
    }

    pub fn is_affine_2d(self) -> bool {
        self.is_finite() && self.x_axis.z == 0.0 && self.y_axis.z == 0.0 && self.z_axis.z == 1.0
    }

    pub const fn transpose(self) -> Self {
        Self::from_rows(self.x_axis, self.y_axis, self.z_axis)
    }

    pub fn determinant(self) -> f32 {
        self.x_axis.dot(self.y_axis.cross(self.z_axis))
    }

    pub fn try_inverse(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let [a, d, g, b, e, h, c, f, i] = self.to_array().map(f64::from);

        let c00 = e * i - f * h;
        let c01 = f * g - d * i;
        let c02 = d * h - e * g;

        let c10 = c * h - b * i;
        let c11 = a * i - c * g;
        let c12 = b * g - a * h;

        let c20 = b * f - c * e;
        let c21 = c * d - a * f;
        let c22 = a * e - b * d;

        let determinant = a * c00 + b * c01 + c * c02;

        if determinant == 0.0 || !determinant.is_finite() {
            return None;
        }

        let result = Self::from_array([
            (c00 / determinant) as f32,
            (c01 / determinant) as f32,
            (c02 / determinant) as f32,
            (c10 / determinant) as f32,
            (c11 / determinant) as f32,
            (c12 / determinant) as f32,
            (c20 / determinant) as f32,
            (c21 / determinant) as f32,
            (c22 / determinant) as f32,
        ]);

        if result.is_finite() {
            Some(result)
        } else {
            None
        }
    }

    pub fn is_finite(self) -> bool {
        self.x_axis.is_finite() && self.y_axis.is_finite() && self.z_axis.is_finite()
    }

    pub fn is_nan(self) -> bool {
        self.x_axis.is_nan() || self.y_axis.is_nan() || self.z_axis.is_nan()
    }

    pub fn approx_eq(self, other: Self, epsilon: f32) -> bool {
        self.x_axis.approx_eq(other.x_axis, epsilon)
            && self.y_axis.approx_eq(other.y_axis, epsilon)
            && self.z_axis.approx_eq(other.z_axis, epsilon)
    }

    pub fn is_orthogonal(self, epsilon: f32) -> bool {
        (self.transpose() * self).approx_eq(Self::IDENTITY, epsilon)
    }
}

impl Default for Matrix3 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Add for Matrix3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
        )
    }
}

impl AddAssign for Matrix3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Matrix3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
        )
    }
}

impl SubAssign for Matrix3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<Vector3> for Matrix3 {
    type Output = Vector3;

    fn mul(self, rhs: Vector3) -> Vector3 {
        self.x_axis * rhs.x + self.y_axis * rhs.y + self.z_axis * rhs.z
    }
}

impl Mul for Matrix3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::from_cols(self * rhs.x_axis, self * rhs.y_axis, self * rhs.z_axis)
    }
}

impl MulAssign for Matrix3 {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<f32> for Matrix3 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::from_cols(self.x_axis * rhs, self.y_axis * rhs, self.z_axis * rhs)
    }
}

impl Mul<Matrix3> for f32 {
    type Output = Matrix3;

    fn mul(self, rhs: Matrix3) -> Matrix3 {
        rhs * self
    }
}

impl MulAssign<f32> for Matrix3 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs;
    }
}

impl Div<f32> for Matrix3 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::from_cols(self.x_axis / rhs, self.y_axis / rhs, self.z_axis / rhs)
    }
}

impl DivAssign<f32> for Matrix3 {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs;
    }
}

impl Neg for Matrix3 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::from_cols(-self.x_axis, -self.y_axis, -self.z_axis)
    }
}

impl From<[f32; 9]> for Matrix3 {
    fn from(values: [f32; 9]) -> Self {
        Self::from_array(values)
    }
}

impl From<Matrix3> for [f32; 9] {
    fn from(matrix: Matrix3) -> Self {
        matrix.to_array()
    }
}

impl Index<usize> for Matrix3 {
    type Output = Vector3;

    fn index(&self, index: usize) -> &Vector3 {
        match index {
            0 => &self.x_axis,
            1 => &self.y_axis,
            2 => &self.z_axis,
            _ => panic!("Matrix3 column out of bounds: {index}"),
        }
    }
}

impl IndexMut<usize> for Matrix3 {
    fn index_mut(&mut self, index: usize) -> &mut Vector3 {
        match index {
            0 => &mut self.x_axis,
            1 => &mut self.y_axis,
            2 => &mut self.z_axis,
            _ => panic!("Matrix3 column out of bounds: {index}"),
        }
    }
}

impl fmt::Display for Matrix3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}, {}, {}]\n[{}, {}, {}]\n[{}, {}, {}]",
            self.x_axis.x,
            self.y_axis.x,
            self.z_axis.x,
            self.x_axis.y,
            self.y_axis.y,
            self.z_axis.y,
            self.x_axis.z,
            self.y_axis.z,
            self.z_axis.z,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    const EPSILON: f32 = 1e-5;

    fn sample() -> Matrix3 {
        Matrix3::from_rows(
            Vector3::new(1.0, 2.0, 3.0),
            Vector3::new(0.0, 1.0, 4.0),
            Vector3::new(5.0, 6.0, 0.0),
        )
    }

    #[test]
    fn default_is_identity() {
        assert_eq!(Matrix3::default(), Matrix3::IDENTITY);
    }

    #[test]
    fn identity_columns() {
        let m = Matrix3::IDENTITY;

        assert_eq!(m.x_axis, Vector3::X);
        assert_eq!(m.y_axis, Vector3::Y);
        assert_eq!(m.z_axis, Vector3::Z);
    }

    #[test]
    fn zero_matrix() {
        assert_eq!(Matrix3::ZERO.to_array(), [0.0; 9]);
    }

    #[test]
    fn construction_from_rows() {
        let m = sample();

        assert_eq!(m.x_axis, Vector3::new(1.0, 0.0, 5.0));
        assert_eq!(m.y_axis, Vector3::new(2.0, 1.0, 6.0));
        assert_eq!(m.z_axis, Vector3::new(3.0, 4.0, 0.0));
    }

    #[test]
    fn column_major_storage() {
        let m = sample();

        assert_eq!(m.to_array(), [1.0, 0.0, 5.0, 2.0, 1.0, 6.0, 3.0, 4.0, 0.0],);
    }

    #[test]
    fn array_round_trip() {
        let m = sample();

        assert_eq!(Matrix3::from_array(m.to_array()), m);
    }

    #[test]
    fn cols_array_round_trip() {
        let m = sample();

        assert_eq!(Matrix3::from_cols_array(m.to_cols_array()), m,);
    }

    #[test]
    fn array_traits() {
        let m = sample();
        let values: [f32; 9] = m.into();

        assert_eq!(Matrix3::from(values), m);
    }

    #[test]
    fn row_and_column_access() {
        let m = sample();

        assert_eq!(m.row(0), Vector3::new(1.0, 2.0, 3.0));
        assert_eq!(m.col(0), Vector3::new(1.0, 0.0, 5.0));
    }

    #[test]
    fn indexing() {
        let mut m = Matrix3::IDENTITY;

        m[1][0] = 4.0;

        assert_eq!(m.y_axis.x, 4.0);
        assert_eq!(m[1][0], 4.0);
    }

    #[test]
    #[should_panic(expected = "Matrix3 column out of bounds")]
    fn invalid_column_index() {
        let _ = Matrix3::IDENTITY[3];
    }

    #[test]
    fn diagonal() {
        let m = Matrix3::from_diagonal(Vector3::new(2.0, 3.0, 4.0));

        assert_eq!(m.to_array(), [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0],);
    }

    #[test]
    fn identity_vector_multiplication() {
        let v = Vector3::new(2.0, 3.0, 4.0);

        assert_eq!(Matrix3::IDENTITY * v, v);
    }

    #[test]
    fn zero_vector_multiplication() {
        assert_eq!(Matrix3::ZERO * Vector3::ONE, Vector3::ZERO,);
    }

    #[test]
    fn matrix_vector_multiplication() {
        let result = sample() * Vector3::new(1.0, 2.0, 3.0);

        assert_eq!(result, Vector3::new(14.0, 14.0, 17.0));
    }

    #[test]
    fn identity_matrix_multiplication() {
        let m = sample();

        assert_eq!(m * Matrix3::IDENTITY, m);
        assert_eq!(Matrix3::IDENTITY * m, m);
    }

    #[test]
    fn zero_matrix_multiplication() {
        let m = sample();

        assert_eq!(m * Matrix3::ZERO, Matrix3::ZERO);
        assert_eq!(Matrix3::ZERO * m, Matrix3::ZERO);
    }

    #[test]
    fn matrix_multiplication() {
        let a = sample();

        let b = Matrix3::from_rows(
            Vector3::new(2.0, 0.0, 1.0),
            Vector3::new(1.0, 3.0, 0.0),
            Vector3::new(0.0, 2.0, 4.0),
        );

        let expected = Matrix3::from_rows(
            Vector3::new(4.0, 12.0, 13.0),
            Vector3::new(1.0, 11.0, 16.0),
            Vector3::new(16.0, 18.0, 5.0),
        );

        assert_eq!(a * b, expected);
    }

    #[test]
    fn addition_and_subtraction() {
        let m = sample();

        assert_eq!(m + Matrix3::ZERO, m);
        assert_eq!(m - m, Matrix3::ZERO);
    }

    #[test]
    fn scalar_multiplication() {
        let m = Matrix3::IDENTITY * 2.0;

        assert_eq!(m, Matrix3::from_diagonal(Vector3::splat(2.0)));
        assert_eq!(2.0 * Matrix3::IDENTITY, m);
    }

    #[test]
    fn scalar_division() {
        assert_eq!((Matrix3::IDENTITY * 2.0) / 2.0, Matrix3::IDENTITY,);
    }

    #[test]
    fn negation() {
        assert_eq!(-Matrix3::IDENTITY, Matrix3::from_diagonal(-Vector3::ONE),);
    }

    #[test]
    fn assignment_operations() {
        let mut m = Matrix3::IDENTITY;

        m += Matrix3::IDENTITY;
        m *= 3.0;
        m -= Matrix3::IDENTITY;
        m /= 5.0;
        m *= Matrix3::IDENTITY;

        assert_eq!(m, Matrix3::IDENTITY);
    }

    #[test]
    fn scaling() {
        let m = Matrix3::from_scale(Vector3::new(2.0, 3.0, 4.0));

        assert_eq!(
            m * Vector3::new(1.0, 2.0, 3.0),
            Vector3::new(2.0, 6.0, 12.0),
        );
    }

    #[test]
    fn rotation_x() {
        let result = Matrix3::from_rotation_x(FRAC_PI_2) * Vector3::Y;

        assert!(result.approx_eq(Vector3::Z, EPSILON));
    }

    #[test]
    fn rotation_y() {
        let result = Matrix3::from_rotation_y(FRAC_PI_2) * Vector3::Z;

        assert!(result.approx_eq(Vector3::X, EPSILON));
    }

    #[test]
    fn rotation_z() {
        let result = Matrix3::from_rotation_z(FRAC_PI_2) * Vector3::X;

        assert!(result.approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn axis_angle_rotation() {
        let m = Matrix3::from_axis_angle(Vector3::Z, FRAC_PI_2).unwrap();

        assert!(m.approx_eq(Matrix3::from_rotation_z(FRAC_PI_2), EPSILON,));
    }

    #[test]
    fn non_unit_axis_rotation() {
        let m = Matrix3::from_axis_angle(Vector3::new(0.0, 5.0, 0.0), FRAC_PI_2).unwrap();

        assert!(m.approx_eq(Matrix3::from_rotation_y(FRAC_PI_2), EPSILON,));
    }

    #[test]
    fn arbitrary_axis_rotation() {
        let axis = Vector3::ONE.normalized();

        let m = Matrix3::from_axis_angle(axis, 0.75).unwrap();

        assert!((m * axis).approx_eq(axis, EPSILON));
        assert!(m.is_orthogonal(EPSILON));
    }

    #[test]
    fn invalid_axis_angle() {
        assert!(Matrix3::from_axis_angle(Vector3::ZERO, 1.0).is_none());

        assert!(Matrix3::from_axis_angle(Vector3::X, f32::NAN).is_none());

        assert!(Matrix3::from_axis_angle(Vector3::splat(f32::INFINITY), 1.0,).is_none());
    }

    #[test]
    fn rotation_preserves_length() {
        let v = Vector3::new(2.0, 3.0, 4.0);
        let m = Matrix3::from_rotation_y(0.75);

        assert!(((m * v).length() - v.length()).abs() <= EPSILON);
    }

    #[test]
    fn translation_2d_point() {
        let m = Matrix3::from_translation_2d(Vector2::new(3.0, 4.0));

        assert_eq!(
            m.transform_point_2d(Vector2::new(1.0, 2.0)),
            Vector2::new(4.0, 6.0),
        );
    }

    #[test]
    fn translation_2d_vector() {
        let m = Matrix3::from_translation_2d(Vector2::new(3.0, 4.0));

        let v = Vector2::new(1.0, 2.0);

        assert_eq!(m.transform_vector_2d(v), v);
    }

    #[test]
    fn scaling_2d() {
        let m = Matrix3::from_scale_2d(Vector2::new(2.0, 3.0));

        assert_eq!(
            m.transform_point_2d(Vector2::new(2.0, 2.0)),
            Vector2::new(4.0, 6.0),
        );
    }

    #[test]
    fn rotation_2d() {
        let m = Matrix3::from_rotation_2d(FRAC_PI_2);

        assert!(
            m.transform_point_2d(Vector2::X)
                .approx_eq(Vector2::Y, EPSILON)
        );
    }

    #[test]
    fn affine_2d_validation() {
        assert!(Matrix3::IDENTITY.is_affine_2d());

        assert!(Matrix3::from_translation_2d(Vector2::ONE).is_affine_2d());

        assert!(!Matrix3::ZERO.is_affine_2d());
    }

    #[test]
    fn transformation_order() {
        let translation = Matrix3::from_translation_2d(Vector2::new(3.0, 0.0));

        let scale = Matrix3::from_scale_2d(Vector2::new(2.0, 2.0));

        let point = Vector2::X;

        assert_eq!(
            (translation * scale).transform_point_2d(point),
            Vector2::new(5.0, 0.0),
        );

        assert_eq!(
            (scale * translation).transform_point_2d(point),
            Vector2::new(8.0, 0.0),
        );
    }

    #[test]
    fn transpose() {
        let m = sample();
        let t = m.transpose();

        assert_eq!(t.row(0), m.col(0));
        assert_eq!(t.col(0), m.row(0));
        assert_eq!(t.transpose(), m);
    }

    #[test]
    fn transpose_product() {
        let a = sample();
        let b = Matrix3::from_rotation_x(0.5);

        assert!(
            (a * b)
                .transpose()
                .approx_eq(b.transpose() * a.transpose(), EPSILON)
        );
    }

    #[test]
    fn identity_determinant() {
        assert_eq!(Matrix3::IDENTITY.determinant(), 1.0);
    }

    #[test]
    fn zero_determinant() {
        assert_eq!(Matrix3::ZERO.determinant(), 0.0);
    }

    #[test]
    fn general_determinant() {
        assert_eq!(sample().determinant(), 1.0);
    }

    #[test]
    fn scale_determinant() {
        let m = Matrix3::from_scale(Vector3::new(2.0, 3.0, 4.0));

        assert_eq!(m.determinant(), 24.0);
    }

    #[test]
    fn rotation_determinant() {
        let m = Matrix3::from_rotation_z(0.75);

        assert!((m.determinant() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn identity_inverse() {
        assert_eq!(Matrix3::IDENTITY.try_inverse(), Some(Matrix3::IDENTITY),);
    }

    #[test]
    fn general_inverse() {
        let m = sample();
        let inverse = m.try_inverse().unwrap();

        let expected = Matrix3::from_rows(
            Vector3::new(-24.0, 18.0, 5.0),
            Vector3::new(20.0, -15.0, -4.0),
            Vector3::new(-5.0, 4.0, 1.0),
        );

        assert!(inverse.approx_eq(expected, EPSILON));

        assert!((m * inverse).approx_eq(Matrix3::IDENTITY, EPSILON));

        assert!((inverse * m).approx_eq(Matrix3::IDENTITY, EPSILON));
    }

    #[test]
    fn singular_inverse() {
        let m = Matrix3::from_scale(Vector3::new(1.0, 0.0, 1.0));

        assert!(m.try_inverse().is_none());
        assert!(Matrix3::ZERO.try_inverse().is_none());
    }

    #[test]
    fn non_finite_inverse() {
        let m = Matrix3::from_diagonal(Vector3::splat(f32::INFINITY));

        assert!(m.try_inverse().is_none());
    }

    #[test]
    fn small_scale_inverse() {
        let m = Matrix3::from_scale(Vector3::splat(1e-20));

        let inverse = m.try_inverse().unwrap();

        assert!((m * inverse).approx_eq(Matrix3::IDENTITY, EPSILON));
    }

    #[test]
    fn large_scale_inverse() {
        let m = Matrix3::from_scale(Vector3::splat(1e20));

        let inverse = m.try_inverse().unwrap();

        assert!((m * inverse).approx_eq(Matrix3::IDENTITY, EPSILON));
    }

    #[test]
    fn inverse_overflow() {
        let m = Matrix3::from_scale(Vector3::splat(f32::from_bits(1)));

        assert!(m.try_inverse().is_none());
    }

    #[test]
    fn rotation_inverse() {
        let m = Matrix3::from_rotation_y(0.75);

        assert!(m.try_inverse().unwrap().approx_eq(m.transpose(), EPSILON));
    }

    #[test]
    fn orthogonality() {
        assert!(Matrix3::from_rotation_x(0.75).is_orthogonal(EPSILON));

        assert!(!Matrix3::from_scale(Vector3::splat(2.0)).is_orthogonal(EPSILON));
    }

    #[test]
    fn validation() {
        assert!(Matrix3::IDENTITY.is_finite());

        let m = Matrix3::from_diagonal(Vector3::splat(f32::NAN));

        assert!(m.is_nan());
        assert!(!m.is_finite());
    }

    #[test]
    fn approximate_equality() {
        let m = Matrix3::IDENTITY;

        assert!(m.approx_eq(m, EPSILON));
        assert!(!m.approx_eq(Matrix3::ZERO, EPSILON));
        assert!(!m.approx_eq(m, -1.0));
    }

    #[test]
    fn display() {
        assert_eq!(
            Matrix3::IDENTITY.to_string(),
            "[1, 0, 0]\n[0, 1, 0]\n[0, 0, 1]",
        );
    }
}
