use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign},
};

use super::{Matrix3, Matrix4, Vector3, Vector4};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quaternion {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0, 0.0);
    pub const IDENTITY: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    pub const fn from_array(values: [f32; 4]) -> Self {
        Self::new(values[0], values[1], values[2], values[3])
    }

    pub const fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }

    pub const fn from_vector4(vector: Vector4) -> Self {
        Self::new(vector.x, vector.y, vector.z, vector.w)
    }

    pub const fn to_vector4(self) -> Vector4 {
        Vector4::new(self.x, self.y, self.z, self.w)
    }

    pub const fn vector(self) -> Vector3 {
        Vector3::new(self.x, self.y, self.z)
    }

    pub fn from_axis_angle(axis: Vector3, angle: f32) -> Option<Self> {
        if !angle.is_finite() {
            return None;
        }

        let axis = axis.try_normalized()?;
        let (sin, cos) = (angle * 0.5).sin_cos();

        Self::new(axis.x * sin, axis.y * sin, axis.z * sin, cos).try_normalized()
    }

    pub fn to_axis_angle(self) -> Option<(Vector3, f32)> {
        let mut quaternion = self.try_normalized()?;

        if quaternion.w < 0.0 {
            quaternion = -quaternion;
        }

        let vector = quaternion.vector();
        let sin = vector.length();

        if sin == 0.0 {
            return Some((Vector3::X, 0.0));
        }

        let axis = vector.try_normalized()?;
        let angle = 2.0 * sin.atan2(quaternion.w);

        Some((axis, angle))
    }

    pub fn from_rotation_x(angle: f32) -> Self {
        let (sin, cos) = (angle * 0.5).sin_cos();

        Self::new(sin, 0.0, 0.0, cos)
    }

    pub fn from_rotation_y(angle: f32) -> Self {
        let (sin, cos) = (angle * 0.5).sin_cos();

        Self::new(0.0, sin, 0.0, cos)
    }

    pub fn from_rotation_z(angle: f32) -> Self {
        let (sin, cos) = (angle * 0.5).sin_cos();

        Self::new(0.0, 0.0, sin, cos)
    }

    pub fn from_euler_xyz(x: f32, y: f32, z: f32) -> Self {
        Self::from_rotation_z(z) * Self::from_rotation_y(y) * Self::from_rotation_x(x)
    }

    pub fn from_rotation_arc(from: Vector3, to: Vector3) -> Option<Self> {
        let from = from.try_normalized()?;
        let to = to.try_normalized()?;

        let dot = from.dot(to).clamp(-1.0, 1.0);
        let cross = from.cross(to);

        if let Some(axis) = cross.try_normalized() {
            let angle = cross.length().atan2(dot);

            return Self::from_axis_angle(axis, angle);
        }

        if dot >= 0.0 {
            return Some(Self::IDENTITY);
        }

        let abs = from.abs();

        let basis = if abs.x <= abs.y && abs.x <= abs.z {
            Vector3::X
        } else if abs.y <= abs.z {
            Vector3::Y
        } else {
            Vector3::Z
        };

        let axis = from.cross(basis).try_normalized()?;

        Some(Self::new(axis.x, axis.y, axis.z, 0.0))
    }

    pub fn from_matrix3(matrix: Matrix3) -> Option<Self> {
        if !matrix.is_finite() {
            return None;
        }

        let x = matrix.x_axis;
        let y = matrix.y_axis;
        let z = matrix.z_axis;

        let epsilon = 1e-4;

        if (x.length_squared() - 1.0).abs() > epsilon
            || (y.length_squared() - 1.0).abs() > epsilon
            || (z.length_squared() - 1.0).abs() > epsilon
            || x.dot(y).abs() > epsilon
            || x.dot(z).abs() > epsilon
            || y.dot(z).abs() > epsilon
            || (matrix.determinant() - 1.0).abs() > epsilon
        {
            return None;
        }

        let m00 = x.x;
        let m01 = y.x;
        let m02 = z.x;

        let m10 = x.y;
        let m11 = y.y;
        let m12 = z.y;

        let m20 = x.z;
        let m21 = y.z;
        let m22 = z.z;

        let trace = m00 + m11 + m22;

        let quaternion = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;

            Self::new((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s)
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;

            Self::new(0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;

            Self::new((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s)
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;

            Self::new((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s)
        };

        quaternion.try_normalized()
    }

    pub fn from_matrix4(matrix: Matrix4) -> Option<Self> {
        if !matrix.is_affine() {
            return None;
        }

        Self::from_matrix3(matrix.to_matrix3())
    }

    pub fn to_matrix3(self) -> Matrix3 {
        let q = self.normalized();

        let xx = q.x * q.x;
        let yy = q.y * q.y;
        let zz = q.z * q.z;

        let xy = q.x * q.y;
        let xz = q.x * q.z;
        let yz = q.y * q.z;

        let wx = q.w * q.x;
        let wy = q.w * q.y;
        let wz = q.w * q.z;

        Matrix3::from_cols(
            Vector3::new(1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy)),
            Vector3::new(2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx)),
            Vector3::new(2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy)),
        )
    }

    pub fn to_matrix4(self) -> Matrix4 {
        Matrix4::from_matrix3(self.to_matrix3())
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y).hypot(self.z).hypot(self.w)
    }

    pub fn try_normalized(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let scale = self
            .x
            .abs()
            .max(self.y.abs())
            .max(self.z.abs())
            .max(self.w.abs());

        if scale == 0.0 {
            return None;
        }

        let scaled = self / scale;

        Some(scaled / scaled.length())
    }

    pub fn normalized(self) -> Self {
        self.try_normalized().unwrap_or(Self::IDENTITY)
    }

    pub fn is_normalized(self, epsilon: f32) -> bool {
        epsilon.is_finite()
            && epsilon >= 0.0
            && self.is_finite()
            && (self.length_squared() - 1.0).abs() <= epsilon
    }

    pub const fn conjugate(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, self.w)
    }

    pub fn try_inverse(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let x = f64::from(self.x);
        let y = f64::from(self.y);
        let z = f64::from(self.z);
        let w = f64::from(self.w);

        let norm = x * x + y * y + z * z + w * w;

        if norm == 0.0 {
            return None;
        }

        let inverse = Self::new(
            (-x / norm) as f32,
            (-y / norm) as f32,
            (-z / norm) as f32,
            (w / norm) as f32,
        );

        inverse.is_finite().then_some(inverse)
    }

    pub fn rotate_vector(self, vector: Vector3) -> Vector3 {
        let quaternion = self.normalized();
        let axis = quaternion.vector();

        let t = axis.cross(vector) * 2.0;

        vector + t * quaternion.w + axis.cross(t)
    }

    pub fn angle_between(self, other: Self) -> Option<f32> {
        let a = self.try_normalized()?;
        let b = other.try_normalized()?;

        let relative = a.conjugate() * b;

        Some(2.0 * relative.vector().length().atan2(relative.w.abs()))
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    pub fn nlerp(self, other: Self, t: f32) -> Option<Self> {
        if !t.is_finite() {
            return None;
        }

        let a = self.try_normalized()?;
        let mut b = other.try_normalized()?;

        if a.dot(b) < 0.0 {
            b = -b;
        }

        a.lerp(b, t).try_normalized()
    }

    pub fn slerp(self, other: Self, t: f32) -> Option<Self> {
        if !t.is_finite() {
            return None;
        }

        let a = self.try_normalized()?;
        let mut b = other.try_normalized()?;

        let mut dot = a.dot(b);

        if dot < 0.0 {
            b = -b;
            dot = -dot;
        }

        dot = dot.clamp(0.0, 1.0);

        if dot > 0.9995 {
            return a.lerp(b, t).try_normalized();
        }

        let theta = dot.acos();
        let sin_theta = theta.sin();

        let weight_a = ((1.0 - t) * theta).sin() / sin_theta;
        let weight_b = (t * theta).sin() / sin_theta;

        (a * weight_a + b * weight_b).try_normalized()
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }

    pub fn is_nan(self) -> bool {
        self.x.is_nan() || self.y.is_nan() || self.z.is_nan() || self.w.is_nan()
    }

    pub fn approx_eq(self, other: Self, epsilon: f32) -> bool {
        self.to_vector4().approx_eq(other.to_vector4(), epsilon)
    }

    pub fn rotation_eq(self, other: Self, epsilon: f32) -> bool {
        if !epsilon.is_finite() || epsilon < 0.0 {
            return false;
        }

        self.angle_between(other)
            .is_some_and(|angle| angle <= epsilon)
    }
}

impl Default for Quaternion {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Add for Quaternion {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}

impl AddAssign for Quaternion {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Quaternion {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

impl SubAssign for Quaternion {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for Quaternion {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
            self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
        )
    }
}

impl MulAssign for Quaternion {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<Vector3> for Quaternion {
    type Output = Vector3;

    fn mul(self, rhs: Vector3) -> Vector3 {
        self.rotate_vector(rhs)
    }
}

impl Mul<f32> for Quaternion {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs)
    }
}

impl Mul<Quaternion> for f32 {
    type Output = Quaternion;

    fn mul(self, rhs: Quaternion) -> Quaternion {
        rhs * self
    }
}

impl MulAssign<f32> for Quaternion {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs;
    }
}

impl Div<f32> for Quaternion {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs, self.w / rhs)
    }
}

impl DivAssign<f32> for Quaternion {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs;
    }
}

impl Neg for Quaternion {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}

impl From<[f32; 4]> for Quaternion {
    fn from(values: [f32; 4]) -> Self {
        Self::from_array(values)
    }
}

impl From<Quaternion> for [f32; 4] {
    fn from(quaternion: Quaternion) -> Self {
        quaternion.to_array()
    }
}

impl From<Vector4> for Quaternion {
    fn from(vector: Vector4) -> Self {
        Self::from_vector4(vector)
    }
}

impl From<Quaternion> for Vector4 {
    fn from(quaternion: Quaternion) -> Self {
        quaternion.to_vector4()
    }
}

impl From<Quaternion> for Matrix3 {
    fn from(quaternion: Quaternion) -> Self {
        quaternion.to_matrix3()
    }
}

impl From<Quaternion> for Matrix4 {
    fn from(quaternion: Quaternion) -> Self {
        quaternion.to_matrix4()
    }
}

impl Index<usize> for Quaternion {
    type Output = f32;

    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            _ => panic!("Quaternion index out of bounds: {index}"),
        }
    }
}

impl IndexMut<usize> for Quaternion {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            _ => panic!("Quaternion index out of bounds: {index}"),
        }
    }
}

impl fmt::Display for Quaternion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {}, {})", self.x, self.y, self.z, self.w,)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

    const EPSILON: f32 = 1e-5;

    #[test]
    fn default_is_identity() {
        assert_eq!(Quaternion::default(), Quaternion::IDENTITY);
    }

    #[test]
    fn construction() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(q.to_array(), [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(q.vector(), Vector3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn array_conversion() {
        let values = [1.0, 2.0, 3.0, 4.0];
        let q = Quaternion::from(values);

        assert_eq!(<[f32; 4]>::from(q), values);
    }

    #[test]
    fn vector4_conversion() {
        let vector = Vector4::new(1.0, 2.0, 3.0, 4.0);
        let q = Quaternion::from(vector);

        assert_eq!(Vector4::from(q), vector);
    }

    #[test]
    fn identity_rotation() {
        let vector = Vector3::new(1.0, 2.0, 3.0);

        assert_eq!(Quaternion::IDENTITY * vector, vector);
    }

    #[test]
    fn rotation_x() {
        let q = Quaternion::from_rotation_x(FRAC_PI_2);

        assert!((q * Vector3::Y).approx_eq(Vector3::Z, EPSILON));
    }

    #[test]
    fn rotation_y() {
        let q = Quaternion::from_rotation_y(FRAC_PI_2);

        assert!((q * Vector3::Z).approx_eq(Vector3::X, EPSILON));
    }

    #[test]
    fn rotation_z() {
        let q = Quaternion::from_rotation_z(FRAC_PI_2);

        assert!((q * Vector3::X).approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn full_rotation() {
        let q = Quaternion::from_rotation_y(TAU);

        assert!(q.rotation_eq(Quaternion::IDENTITY, EPSILON));
    }

    #[test]
    fn axis_angle() {
        let q = Quaternion::from_axis_angle(Vector3::new(0.0, 0.0, 5.0), FRAC_PI_2).unwrap();

        assert!(q.rotation_eq(Quaternion::from_rotation_z(FRAC_PI_2), EPSILON,));
    }

    #[test]
    fn invalid_axis_angle() {
        assert!(Quaternion::from_axis_angle(Vector3::ZERO, 1.0).is_none());

        assert!(Quaternion::from_axis_angle(Vector3::X, f32::NAN).is_none());
    }

    #[test]
    fn axis_angle_round_trip() {
        let q = Quaternion::from_axis_angle(Vector3::new(1.0, 2.0, 3.0), 1.5).unwrap();

        let (axis, angle) = q.to_axis_angle().unwrap();
        let result = Quaternion::from_axis_angle(axis, angle).unwrap();

        assert!(q.rotation_eq(result, EPSILON));
    }

    #[test]
    fn identity_axis_angle() {
        let (axis, angle) = Quaternion::IDENTITY.to_axis_angle().unwrap();

        assert_eq!(axis, Vector3::X);
        assert_eq!(angle, 0.0);
    }

    #[test]
    fn dot_product() {
        let a = Quaternion::new(1.0, 2.0, 3.0, 4.0);
        let b = Quaternion::new(2.0, 3.0, 4.0, 5.0);

        assert_eq!(a.dot(b), 40.0);
    }

    #[test]
    fn length() {
        let q = Quaternion::new(1.0, 2.0, 2.0, 0.0);

        assert_eq!(q.length_squared(), 9.0);
        assert_eq!(q.length(), 3.0);
    }

    #[test]
    fn normalization() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);

        assert!(q.normalized().is_normalized(EPSILON));
    }

    #[test]
    fn zero_normalization() {
        assert!(Quaternion::ZERO.try_normalized().is_none());

        assert_eq!(Quaternion::ZERO.normalized(), Quaternion::IDENTITY,);
    }

    #[test]
    fn non_finite_normalization() {
        let q = Quaternion::new(f32::INFINITY, 0.0, 0.0, 1.0);

        assert!(q.try_normalized().is_none());
    }

    #[test]
    fn large_normalization() {
        let q = Quaternion::new(f32::MAX, f32::MAX, f32::MAX, f32::MAX);

        assert!(
            q.normalized()
                .approx_eq(Quaternion::new(0.5, 0.5, 0.5, 0.5), EPSILON,)
        );
    }

    #[test]
    fn small_normalization() {
        let q = Quaternion::new(1e-30, 1e-30, 1e-30, 1e-30);

        assert!(q.normalized().is_normalized(EPSILON));
    }

    #[test]
    fn conjugate() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(q.conjugate(), Quaternion::new(-1.0, -2.0, -3.0, 4.0),);
    }

    #[test]
    fn unit_inverse() {
        let q = Quaternion::from_rotation_y(0.75);

        assert!(q.try_inverse().unwrap().approx_eq(q.conjugate(), EPSILON));
    }

    #[test]
    fn general_inverse() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);
        let inverse = q.try_inverse().unwrap();

        assert!((q * inverse).approx_eq(Quaternion::IDENTITY, EPSILON,));

        assert!((inverse * q).approx_eq(Quaternion::IDENTITY, EPSILON,));
    }

    #[test]
    fn invalid_inverse() {
        assert!(Quaternion::ZERO.try_inverse().is_none());

        assert!(
            Quaternion::new(f32::from_bits(1), 0.0, 0.0, 0.0)
                .try_inverse()
                .is_none()
        );
    }

    #[test]
    fn identity_multiplication() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(q * Quaternion::IDENTITY, q);
        assert_eq!(Quaternion::IDENTITY * q, q);
    }

    #[test]
    fn rotation_composition() {
        let a = Quaternion::from_rotation_x(FRAC_PI_2);
        let b = Quaternion::from_rotation_y(FRAC_PI_2);
        let vector = Vector3::new(1.0, 2.0, 3.0);

        assert!(((b * a) * vector).approx_eq(b * (a * vector), EPSILON));
    }

    #[test]
    fn non_commutative_multiplication() {
        let a = Quaternion::from_rotation_x(FRAC_PI_2);
        let b = Quaternion::from_rotation_y(FRAC_PI_2);

        assert!(!(a * b).rotation_eq(b * a, EPSILON));
    }

    #[test]
    fn hamilton_product() {
        let i = Quaternion::new(1.0, 0.0, 0.0, 0.0);
        let j = Quaternion::new(0.0, 1.0, 0.0, 0.0);
        let k = Quaternion::new(0.0, 0.0, 1.0, 0.0);

        assert_eq!(i * j, k);
        assert_eq!(j * i, -k);
        assert_eq!(i * i, -Quaternion::IDENTITY);
    }

    #[test]
    fn euler_xyz() {
        let q = Quaternion::from_euler_xyz(0.3, 0.5, 0.7);

        let expected = Matrix3::from_rotation_z(0.7)
            * Matrix3::from_rotation_y(0.5)
            * Matrix3::from_rotation_x(0.3);

        assert!(q.to_matrix3().approx_eq(expected, EPSILON));
    }

    #[test]
    fn matrix3_conversion() {
        let q = Quaternion::from_rotation_y(0.75);

        assert!(
            q.to_matrix3()
                .approx_eq(Matrix3::from_rotation_y(0.75), EPSILON)
        );
    }

    #[test]
    fn matrix4_conversion() {
        let q = Quaternion::from_rotation_x(0.75);

        assert!(
            q.to_matrix4()
                .approx_eq(Matrix4::from_rotation_x(0.75), EPSILON)
        );
    }

    #[test]
    fn matrix3_round_trip() {
        for axis in [Vector3::X, Vector3::Y, Vector3::Z, Vector3::ONE] {
            for angle in [0.0, 0.75, FRAC_PI_2, PI, 4.0] {
                let q = Quaternion::from_axis_angle(axis, angle).unwrap();
                let result = Quaternion::from_matrix3(q.to_matrix3()).unwrap();

                assert!(q.rotation_eq(result, EPSILON));
            }
        }
    }

    #[test]
    fn matrix4_round_trip() {
        let q = Quaternion::from_rotation_y(1.25);

        let matrix = Matrix4::from_translation(Vector3::ONE) * q.to_matrix4();

        let result = Quaternion::from_matrix4(matrix).unwrap();

        assert!(q.rotation_eq(result, EPSILON));
    }

    #[test]
    fn invalid_matrix_conversion() {
        assert!(Quaternion::from_matrix3(Matrix3::ZERO).is_none());

        assert!(Quaternion::from_matrix3(Matrix3::from_scale(Vector3::splat(2.0)),).is_none());

        assert!(
            Quaternion::from_matrix3(Matrix3::from_scale(Vector3::new(-1.0, 1.0, 1.0)),).is_none()
        );

        assert!(
            Quaternion::from_matrix4(Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0).unwrap(),)
                .is_none()
        );
    }

    #[test]
    fn matrix_rotation_matches_vector_rotation() {
        let q = Quaternion::from_euler_xyz(0.3, 0.5, 0.7);
        let vector = Vector3::new(2.0, 3.0, 4.0);

        assert!((q * vector).approx_eq(q.to_matrix3() * vector, EPSILON));
    }

    #[test]
    fn rotation_preserves_length() {
        let q = Quaternion::from_euler_xyz(0.3, 0.5, 0.7);
        let vector = Vector3::new(2.0, 3.0, 4.0);

        assert!(((q * vector).length() - vector.length()).abs() <= EPSILON);
    }

    #[test]
    fn rotation_arc() {
        let q = Quaternion::from_rotation_arc(Vector3::X, Vector3::Y).unwrap();

        assert!((q * Vector3::X).approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn parallel_rotation_arc() {
        let q = Quaternion::from_rotation_arc(Vector3::X, Vector3::X * 5.0).unwrap();

        assert!(q.rotation_eq(Quaternion::IDENTITY, EPSILON));
    }

    #[test]
    fn opposite_rotation_arc() {
        let q = Quaternion::from_rotation_arc(Vector3::X, -Vector3::X).unwrap();

        assert!((q * Vector3::X).approx_eq(-Vector3::X, EPSILON));
    }

    #[test]
    fn invalid_rotation_arc() {
        assert!(Quaternion::from_rotation_arc(Vector3::ZERO, Vector3::X).is_none());
    }

    #[test]
    fn angle_between() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_y(FRAC_PI_2);

        assert!((a.angle_between(b).unwrap() - FRAC_PI_2).abs() <= EPSILON);
    }

    #[test]
    fn equivalent_orientations() {
        let q = Quaternion::from_rotation_x(0.75);

        assert_ne!(q, -q);
        assert!(!q.approx_eq(-q, EPSILON));
        assert!(q.rotation_eq(-q, EPSILON));
    }

    #[test]
    fn lerp() {
        let a = Quaternion::ZERO;
        let b = Quaternion::IDENTITY;

        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.5), b * 0.5);
    }

    #[test]
    fn nlerp() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_z(FRAC_PI_2);

        let result = a.nlerp(b, 0.5).unwrap();

        assert!(result.is_normalized(EPSILON));

        assert!(result.rotation_eq(Quaternion::from_rotation_z(FRAC_PI_4), EPSILON,));
    }

    #[test]
    fn slerp() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_y(FRAC_PI_2);

        let result = a.slerp(b, 0.5).unwrap();

        assert!(result.rotation_eq(Quaternion::from_rotation_y(FRAC_PI_4), EPSILON,));
    }

    #[test]
    fn slerp_endpoints() {
        let a = Quaternion::from_rotation_x(0.25);
        let b = Quaternion::from_rotation_y(1.25);

        assert!(a.slerp(b, 0.0).unwrap().rotation_eq(a, EPSILON));
        assert!(a.slerp(b, 1.0).unwrap().rotation_eq(b, EPSILON));
    }

    #[test]
    fn slerp_constant_angular_velocity() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_y(2.0);

        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let result = a.slerp(b, t).unwrap();
            let angle = a.angle_between(result).unwrap();

            assert!((angle - 2.0 * t).abs() <= EPSILON);
        }
    }

    #[test]
    fn slerp_shortest_path() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_y(1.5 * PI);

        let result = a.slerp(b, 0.5).unwrap();

        assert!(result.rotation_eq(Quaternion::from_rotation_y(-FRAC_PI_4), EPSILON,));
    }

    #[test]
    fn slerp_equivalent_orientations() {
        let q = Quaternion::from_rotation_y(0.75);

        assert!(q.slerp(-q, 0.5).unwrap().rotation_eq(q, EPSILON));
    }

    #[test]
    fn slerp_small_angle() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_x(0.0001);

        assert!(
            a.slerp(b, 0.5)
                .unwrap()
                .rotation_eq(Quaternion::from_rotation_x(0.00005), EPSILON,)
        );
    }

    #[test]
    fn invalid_interpolation() {
        let q = Quaternion::IDENTITY;

        assert!(q.slerp(Quaternion::ZERO, 0.5).is_none());
        assert!(q.nlerp(Quaternion::ZERO, 0.5).is_none());
        assert!(q.slerp(q, f32::NAN).is_none());
        assert!(q.nlerp(q, f32::INFINITY).is_none());
    }

    #[test]
    fn scalar_operations() {
        let q = Quaternion::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(q * 2.0, 2.0 * q);
        assert_eq!((q * 2.0) / 2.0, q);
        assert_eq!(q + (-q), Quaternion::ZERO);
        assert_eq!(q - q, Quaternion::ZERO);
    }

    #[test]
    fn assignment_operations() {
        let mut q = Quaternion::IDENTITY;

        q += Quaternion::IDENTITY;
        q *= 3.0;
        q -= Quaternion::IDENTITY;
        q /= 5.0;
        q *= Quaternion::IDENTITY;

        assert_eq!(q, Quaternion::IDENTITY);
    }

    #[test]
    fn indexing() {
        let mut q = Quaternion::IDENTITY;

        q[0] = 2.0;

        assert_eq!(q.x, 2.0);
        assert_eq!(q[3], 1.0);
    }

    #[test]
    #[should_panic(expected = "Quaternion index out of bounds")]
    fn invalid_index() {
        let _ = Quaternion::IDENTITY[4];
    }

    #[test]
    fn validation() {
        assert!(Quaternion::IDENTITY.is_finite());

        let q = Quaternion::new(f32::NAN, 0.0, 0.0, 1.0);

        assert!(q.is_nan());
        assert!(!q.is_finite());
        assert!(!q.is_normalized(EPSILON));
    }

    #[test]
    fn display() {
        assert_eq!(Quaternion::IDENTITY.to_string(), "(0, 0, 0, 1)",);
    }
}
