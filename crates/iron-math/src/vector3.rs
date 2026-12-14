use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign},
};

use super::Vector2;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);

    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    pub const NEG_X: Self = Self::new(-1.0, 0.0, 0.0);
    pub const NEG_Y: Self = Self::new(0.0, -1.0, 0.0);
    pub const NEG_Z: Self = Self::new(0.0, 0.0, -1.0);

    pub const RIGHT: Self = Self::X;
    pub const LEFT: Self = Self::NEG_X;

    pub const UP: Self = Self::Y;
    pub const DOWN: Self = Self::NEG_Y;

    pub const FORWARD: Self = Self::NEG_Z;
    pub const BACKWARD: Self = Self::Z;

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub const fn splat(value: f32) -> Self {
        Self::new(value, value, value)
    }

    pub const fn from_array(values: [f32; 3]) -> Self {
        Self::new(values[0], values[1], values[2])
    }

    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub const fn from_vector2(vector: Vector2, z: f32) -> Self {
        Self::new(vector.x, vector.y, z)
    }

    pub const fn xy(self) -> Vector2 {
        Vector2::new(self.x, self.y)
    }

    pub const fn xz(self) -> Vector2 {
        Vector2::new(self.x, self.z)
    }

    pub const fn yz(self) -> Vector2 {
        Vector2::new(self.y, self.z)
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y).hypot(self.z)
    }

    pub fn distance_squared(self, other: Self) -> f32 {
        (self - other).length_squared()
    }

    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    pub fn try_normalized(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let scale = self.x.abs().max(self.y.abs()).max(self.z.abs());

        if scale == 0.0 {
            return None;
        }

        let scaled = self / scale;

        Some(scaled / scaled.length())
    }

    pub fn normalized(self) -> Self {
        self.try_normalized().unwrap_or(Self::ZERO)
    }

    pub fn angle_between(self, other: Self) -> Option<f32> {
        let a = self.try_normalized()?;
        let b = other.try_normalized()?;

        let sin = a.cross(b).length();
        let cos = a.dot(b).clamp(-1.0, 1.0);

        Some(sin.atan2(cos))
    }

    pub fn project_onto(self, direction: Self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let axis = direction.try_normalized()?;

        let result = axis * self.dot(axis);

        if result.is_finite() {
            Some(result)
        } else {
            None
        }
    }

    pub fn reject_from(self, direction: Self) -> Option<Self> {
        let projection = self.project_onto(direction)?;

        let result = self - projection;

        if result.is_finite() {
            Some(result)
        } else {
            None
        }
    }

    pub fn reflect(self, normal: Self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }

        let normal = normal.try_normalized()?;

        let result = self - normal * (2.0 * self.dot(normal));

        if result.is_finite() {
            Some(result)
        } else {
            None
        }
    }

    pub fn rotate_around_axis(self, axis: Self, angle: f32) -> Option<Self> {
        if !self.is_finite() || !angle.is_finite() {
            return None;
        }

        let axis = axis.try_normalized()?;

        let (sin, cos) = angle.sin_cos();

        let result = self * cos + axis.cross(self) * sin + axis * (axis.dot(self) * (1.0 - cos));

        if result.is_finite() {
            Some(result)
        } else {
            None
        }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
        )
    }

    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
        )
    }

    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs())
    }

    pub fn floor(self) -> Self {
        Self::new(self.x.floor(), self.y.floor(), self.z.floor())
    }

    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil(), self.z.ceil())
    }

    pub fn round(self) -> Self {
        Self::new(self.x.round(), self.y.round(), self.z.round())
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn is_nan(self) -> bool {
        self.x.is_nan() || self.y.is_nan() || self.z.is_nan()
    }

    pub fn approx_eq(self, other: Self, epsilon: f32) -> bool {
        if !epsilon.is_finite() || epsilon < 0.0 {
            return false;
        }

        if !self.is_finite() || !other.is_finite() {
            return false;
        }

        (self.x - other.x).abs() <= epsilon
            && (self.y - other.y).abs() <= epsilon
            && (self.z - other.z).abs() <= epsilon
    }
}

impl Add for Vector3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for Vector3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vector3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Vector3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<f32> for Vector3 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl Mul<Vector3> for f32 {
    type Output = Vector3;

    fn mul(self, rhs: Vector3) -> Vector3 {
        rhs * self
    }
}

impl MulAssign<f32> for Vector3 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs;
    }
}

impl Mul for Vector3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl MulAssign for Vector3 {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Div<f32> for Vector3 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl DivAssign<f32> for Vector3 {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs;
    }
}

impl Div for Vector3 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z)
    }
}

impl DivAssign for Vector3 {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl Neg for Vector3 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl From<[f32; 3]> for Vector3 {
    fn from(values: [f32; 3]) -> Self {
        Self::from_array(values)
    }
}

impl From<Vector3> for [f32; 3] {
    fn from(vector: Vector3) -> Self {
        vector.to_array()
    }
}

impl Index<usize> for Vector3 {
    type Output = f32;

    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("Vector3 index out of bounds: {index}"),
        }
    }
}

impl IndexMut<usize> for Vector3 {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            _ => panic!("Vector3 index out of bounds: {index}"),
        }
    }
}

impl fmt::Display for Vector3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    const EPSILON: f32 = 1e-6;

    #[test]
    fn construction() {
        let v = Vector3::new(1.0, 2.0, 3.0);

        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 3.0);
    }

    #[test]
    fn default_is_zero() {
        assert_eq!(Vector3::default(), Vector3::ZERO);
    }

    #[test]
    fn splat() {
        assert_eq!(Vector3::splat(2.0), Vector3::new(2.0, 2.0, 2.0),);
    }

    #[test]
    fn directions() {
        assert_eq!(Vector3::RIGHT, Vector3::X);
        assert_eq!(Vector3::LEFT, Vector3::NEG_X);
        assert_eq!(Vector3::UP, Vector3::Y);
        assert_eq!(Vector3::DOWN, Vector3::NEG_Y);
        assert_eq!(Vector3::FORWARD, Vector3::NEG_Z);
        assert_eq!(Vector3::BACKWARD, Vector3::Z);
    }

    #[test]
    fn array_conversion() {
        let v = Vector3::from([1.0, 2.0, 3.0]);

        assert_eq!(v.to_array(), [1.0, 2.0, 3.0]);

        let array: [f32; 3] = v.into();

        assert_eq!(array, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn vector2_conversion() {
        let v = Vector3::from_vector2(Vector2::new(1.0, 2.0), 3.0);

        assert_eq!(v, Vector3::new(1.0, 2.0, 3.0));

        assert_eq!(v.xy(), Vector2::new(1.0, 2.0));
        assert_eq!(v.xz(), Vector2::new(1.0, 3.0));
        assert_eq!(v.yz(), Vector2::new(2.0, 3.0));
    }

    #[test]
    fn addition() {
        assert_eq!(
            Vector3::new(1.0, 2.0, 3.0) + Vector3::new(4.0, 5.0, 6.0),
            Vector3::new(5.0, 7.0, 9.0),
        );
    }

    #[test]
    fn subtraction() {
        assert_eq!(
            Vector3::new(5.0, 7.0, 9.0) - Vector3::new(1.0, 2.0, 3.0),
            Vector3::new(4.0, 5.0, 6.0),
        );
    }

    #[test]
    fn scalar_multiplication() {
        let v = Vector3::new(1.0, 2.0, 3.0);
        let expected = Vector3::new(2.0, 4.0, 6.0);

        assert_eq!(v * 2.0, expected);
        assert_eq!(2.0 * v, expected);
    }

    #[test]
    fn component_multiplication() {
        assert_eq!(
            Vector3::new(1.0, 2.0, 3.0) * Vector3::new(4.0, 5.0, 6.0),
            Vector3::new(4.0, 10.0, 18.0),
        );
    }

    #[test]
    fn scalar_division() {
        assert_eq!(
            Vector3::new(2.0, 4.0, 6.0) / 2.0,
            Vector3::new(1.0, 2.0, 3.0),
        );
    }

    #[test]
    fn component_division() {
        assert_eq!(
            Vector3::new(4.0, 10.0, 18.0) / Vector3::new(4.0, 5.0, 6.0),
            Vector3::new(1.0, 2.0, 3.0),
        );
    }

    #[test]
    fn assignment_operations() {
        let mut v = Vector3::ONE;

        v += Vector3::ONE;
        v *= 3.0;
        v -= Vector3::ONE;
        v /= 5.0;

        assert_eq!(v, Vector3::ONE);

        v *= Vector3::new(2.0, 3.0, 4.0);
        v /= Vector3::new(2.0, 3.0, 4.0);

        assert_eq!(v, Vector3::ONE);
    }

    #[test]
    fn negation() {
        assert_eq!(-Vector3::X, Vector3::NEG_X);
        assert_eq!(-Vector3::Y, Vector3::NEG_Y);
        assert_eq!(-Vector3::Z, Vector3::NEG_Z);
    }

    #[test]
    fn dot_product() {
        let a = Vector3::new(1.0, 2.0, 3.0);
        let b = Vector3::new(4.0, 5.0, 6.0);

        assert_eq!(a.dot(b), 32.0);
        assert_eq!(Vector3::X.dot(Vector3::Y), 0.0);
        assert_eq!(Vector3::X.dot(Vector3::NEG_X), -1.0);
    }

    #[test]
    fn cross_product() {
        assert_eq!(Vector3::X.cross(Vector3::Y), Vector3::Z);
        assert_eq!(Vector3::Y.cross(Vector3::Z), Vector3::X);
        assert_eq!(Vector3::Z.cross(Vector3::X), Vector3::Y);
    }

    #[test]
    fn cross_product_anticommutativity() {
        let a = Vector3::new(1.0, 2.0, 3.0);
        let b = Vector3::new(4.0, 5.0, 6.0);

        assert_eq!(a.cross(b), -b.cross(a));
    }

    #[test]
    fn cross_product_orthogonality() {
        let a = Vector3::new(1.0, 2.0, 3.0);
        let b = Vector3::new(4.0, 5.0, 6.0);

        let c = a.cross(b);

        assert!(c.dot(a).abs() <= EPSILON);
        assert!(c.dot(b).abs() <= EPSILON);
    }

    #[test]
    fn cross_product_parallel_vectors() {
        assert_eq!(Vector3::X.cross(Vector3::X * 5.0), Vector3::ZERO,);
    }

    #[test]
    fn length() {
        let v = Vector3::new(2.0, 3.0, 6.0);

        assert_eq!(v.length_squared(), 49.0);
        assert!((v.length() - 7.0).abs() <= EPSILON);
    }

    #[test]
    fn distance() {
        let a = Vector3::new(1.0, 2.0, 3.0);
        let b = Vector3::new(3.0, 5.0, 9.0);

        assert_eq!(a.distance_squared(b), 49.0);
        assert!((a.distance(b) - 7.0).abs() <= EPSILON);
    }

    #[test]
    fn normalization() {
        let v = Vector3::new(2.0, 3.0, 6.0).normalized();

        assert!((v.length() - 1.0).abs() <= EPSILON);

        assert!(v.approx_eq(Vector3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0), EPSILON,));
    }

    #[test]
    fn zero_normalization() {
        assert!(Vector3::ZERO.try_normalized().is_none());
        assert_eq!(Vector3::ZERO.normalized(), Vector3::ZERO);
    }

    #[test]
    fn non_finite_normalization() {
        assert!(Vector3::new(f32::NAN, 1.0, 0.0).try_normalized().is_none());

        assert!(
            Vector3::new(0.0, f32::INFINITY, 1.0)
                .try_normalized()
                .is_none()
        );
    }

    #[test]
    fn large_vector_normalization() {
        let v = Vector3::splat(f32::MAX).normalized();

        assert!(v.is_finite());
        assert!((v.length() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn small_vector_normalization() {
        let v = Vector3::splat(f32::MIN_POSITIVE).normalized();

        assert!((v.length() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn angle_between_vectors() {
        let angle = Vector3::X.angle_between(Vector3::Y).unwrap();

        assert!((angle - FRAC_PI_2).abs() <= EPSILON);
    }

    #[test]
    fn angle_between_parallel_vectors() {
        let angle = Vector3::X.angle_between(Vector3::X * 2.0).unwrap();

        assert!(angle.abs() <= EPSILON);
    }

    #[test]
    fn angle_between_opposite_vectors() {
        let angle = Vector3::X.angle_between(Vector3::NEG_X).unwrap();

        assert!((angle - PI).abs() <= EPSILON);
    }

    #[test]
    fn invalid_angle() {
        assert!(Vector3::ZERO.angle_between(Vector3::X).is_none());
    }

    #[test]
    fn projection() {
        let v = Vector3::new(3.0, 4.0, 5.0);

        let projected = v.project_onto(Vector3::X).unwrap();

        assert_eq!(projected, Vector3::new(3.0, 0.0, 0.0));
    }

    #[test]
    fn projection_non_unit_direction() {
        let v = Vector3::new(3.0, 4.0, 5.0);

        assert!(
            v.project_onto(Vector3::X * 10.0)
                .unwrap()
                .approx_eq(Vector3::new(3.0, 0.0, 0.0), EPSILON,)
        );
    }

    #[test]
    fn invalid_projection() {
        assert!(Vector3::ONE.project_onto(Vector3::ZERO).is_none());
    }

    #[test]
    fn rejection() {
        let v = Vector3::new(3.0, 4.0, 5.0);

        let rejected = v.reject_from(Vector3::X).unwrap();

        assert_eq!(rejected, Vector3::new(0.0, 4.0, 5.0));
        assert_eq!(rejected.dot(Vector3::X), 0.0);
    }

    #[test]
    fn projection_rejection_reconstruction() {
        let v = Vector3::new(3.0, 4.0, 5.0);
        let direction = Vector3::new(1.0, 2.0, 3.0);

        let projected = v.project_onto(direction).unwrap();
        let rejected = v.reject_from(direction).unwrap();

        assert!((projected + rejected).approx_eq(v, EPSILON));
    }

    #[test]
    fn reflection() {
        let incident = Vector3::new(1.0, -1.0, 0.0);

        let reflected = incident.reflect(Vector3::UP).unwrap();

        assert_eq!(reflected, Vector3::new(1.0, 1.0, 0.0));
    }

    #[test]
    fn reflection_preserves_length() {
        let v = Vector3::new(1.0, -2.0, 3.0);
        let reflected = v.reflect(Vector3::UP).unwrap();

        assert!((v.length() - reflected.length()).abs() <= EPSILON);
    }

    #[test]
    fn invalid_reflection() {
        assert!(Vector3::ONE.reflect(Vector3::ZERO).is_none());
    }

    #[test]
    fn rotation_around_axis() {
        let v = Vector3::X
            .rotate_around_axis(Vector3::Z, FRAC_PI_2)
            .unwrap();

        assert!(v.approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn rotation_around_y_axis() {
        let v = Vector3::FORWARD
            .rotate_around_axis(Vector3::UP, FRAC_PI_2)
            .unwrap();

        assert!(v.approx_eq(Vector3::LEFT, EPSILON));
    }

    #[test]
    fn rotation_preserves_length() {
        let v = Vector3::new(1.0, 2.0, 3.0);

        let rotated = v
            .rotate_around_axis(Vector3::new(2.0, 1.0, 3.0), 1.0)
            .unwrap();

        assert!((v.length() - rotated.length()).abs() <= EPSILON);
    }

    #[test]
    fn invalid_rotation() {
        assert!(
            Vector3::ONE
                .rotate_around_axis(Vector3::ZERO, 1.0)
                .is_none()
        );

        assert!(
            Vector3::ONE
                .rotate_around_axis(Vector3::X, f32::NAN)
                .is_none()
        );
    }

    #[test]
    fn interpolation() {
        let a = Vector3::ZERO;
        let b = Vector3::new(10.0, 20.0, 30.0);

        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);

        assert_eq!(a.lerp(b, 0.5), Vector3::new(5.0, 10.0, 15.0),);

        assert_eq!(a.lerp(b, 2.0), b * 2.0);
    }

    #[test]
    fn min_and_max() {
        let a = Vector3::new(1.0, 5.0, 3.0);
        let b = Vector3::new(3.0, 2.0, 4.0);

        assert_eq!(a.min(b), Vector3::new(1.0, 2.0, 3.0));
        assert_eq!(a.max(b), Vector3::new(3.0, 5.0, 4.0));
    }

    #[test]
    fn component_operations() {
        let v = Vector3::new(-1.25, 2.75, -3.5);

        assert_eq!(v.abs(), Vector3::new(1.25, 2.75, 3.5));
        assert_eq!(v.floor(), Vector3::new(-2.0, 2.0, -4.0));
        assert_eq!(v.ceil(), Vector3::new(-1.0, 3.0, -3.0));
        assert_eq!(v.round(), Vector3::new(-1.0, 3.0, -4.0));
    }

    #[test]
    fn validation() {
        assert!(Vector3::ONE.is_finite());

        assert!(!Vector3::new(0.0, 0.0, f32::INFINITY).is_finite());

        assert!(Vector3::new(0.0, 0.0, f32::NAN).is_nan());

        assert!(!Vector3::ZERO.is_nan());
    }

    #[test]
    fn approximate_equality() {
        assert!(Vector3::ONE.approx_eq(Vector3::new(1.0, 1.0, 1.00001), 0.001,));

        assert!(!Vector3::ONE.approx_eq(Vector3::ZERO, EPSILON));
        assert!(!Vector3::ONE.approx_eq(Vector3::ONE, -1.0));
        assert!(!Vector3::ONE.approx_eq(Vector3::ONE, f32::NAN));
    }

    #[test]
    fn indexing() {
        let mut v = Vector3::new(1.0, 2.0, 3.0);

        assert_eq!(v[0], 1.0);
        assert_eq!(v[1], 2.0);
        assert_eq!(v[2], 3.0);

        v[2] = 5.0;

        assert_eq!(v.z, 5.0);
    }

    #[test]
    #[should_panic(expected = "Vector3 index out of bounds")]
    fn invalid_index() {
        let _ = Vector3::ZERO[3];
    }

    #[test]
    fn display() {
        assert_eq!(Vector3::new(1.0, 2.0, 3.0).to_string(), "(1, 2, 3)",);
    }
}
