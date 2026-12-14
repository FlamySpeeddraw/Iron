use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign},
};

use super::{Vector2, Vector3};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vector4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vector4 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0, 1.0);

    pub const X: Self = Self::new(1.0, 0.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0, 0.0);
    pub const W: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    pub const NEG_X: Self = Self::new(-1.0, 0.0, 0.0, 0.0);
    pub const NEG_Y: Self = Self::new(0.0, -1.0, 0.0, 0.0);
    pub const NEG_Z: Self = Self::new(0.0, 0.0, -1.0, 0.0);
    pub const NEG_W: Self = Self::new(0.0, 0.0, 0.0, -1.0);

    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    pub const fn splat(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    pub const fn from_array(values: [f32; 4]) -> Self {
        Self::new(values[0], values[1], values[2], values[3])
    }

    pub const fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }

    pub const fn from_vector2(vector: Vector2, z: f32, w: f32) -> Self {
        Self::new(vector.x, vector.y, z, w)
    }

    pub const fn from_vector3(vector: Vector3, w: f32) -> Self {
        Self::new(vector.x, vector.y, vector.z, w)
    }

    pub const fn xy(self) -> Vector2 {
        Vector2::new(self.x, self.y)
    }

    pub const fn xz(self) -> Vector2 {
        Vector2::new(self.x, self.z)
    }

    pub const fn xw(self) -> Vector2 {
        Vector2::new(self.x, self.w)
    }

    pub const fn yz(self) -> Vector2 {
        Vector2::new(self.y, self.z)
    }

    pub const fn yw(self) -> Vector2 {
        Vector2::new(self.y, self.w)
    }

    pub const fn zw(self) -> Vector2 {
        Vector2::new(self.z, self.w)
    }

    pub const fn xyz(self) -> Vector3 {
        Vector3::new(self.x, self.y, self.z)
    }

    pub const fn xyw(self) -> Vector3 {
        Vector3::new(self.x, self.y, self.w)
    }

    pub const fn xzw(self) -> Vector3 {
        Vector3::new(self.x, self.z, self.w)
    }

    pub const fn yzw(self) -> Vector3 {
        Vector3::new(self.y, self.z, self.w)
    }

    pub const fn from_point(point: Vector3) -> Self {
        Self::from_vector3(point, 1.0)
    }

    pub const fn from_direction(direction: Vector3) -> Self {
        Self::from_vector3(direction, 0.0)
    }

    pub fn is_point(self) -> bool {
        self.is_finite() && self.w == 1.0
    }

    pub fn is_direction(self) -> bool {
        self.is_finite() && self.w == 0.0
    }

    pub fn perspective_divide(self) -> Option<Vector3> {
        if !self.is_finite() || self.w == 0.0 {
            return None;
        }

        let result = self.xyz() / self.w;

        if result.is_finite() {
            Some(result)
        } else {
            None
        }
    }

    pub fn homogenized(self) -> Option<Self> {
        let point = self.perspective_divide()?;

        Some(Self::from_point(point))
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
        self.try_normalized().unwrap_or(Self::ZERO)
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
            self.w.min(other.w),
        )
    }

    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
            self.w.max(other.w),
        )
    }

    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs())
    }

    pub fn floor(self) -> Self {
        Self::new(
            self.x.floor(),
            self.y.floor(),
            self.z.floor(),
            self.w.floor(),
        )
    }

    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil(), self.z.ceil(), self.w.ceil())
    }

    pub fn round(self) -> Self {
        Self::new(
            self.x.round(),
            self.y.round(),
            self.z.round(),
            self.w.round(),
        )
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }

    pub fn is_nan(self) -> bool {
        self.x.is_nan() || self.y.is_nan() || self.z.is_nan() || self.w.is_nan()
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
            && (self.w - other.w).abs() <= epsilon
    }
}

impl Add for Vector4 {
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

impl AddAssign for Vector4 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vector4 {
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

impl SubAssign for Vector4 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<f32> for Vector4 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs)
    }
}

impl Mul<Vector4> for f32 {
    type Output = Vector4;

    fn mul(self, rhs: Vector4) -> Vector4 {
        rhs * self
    }
}

impl MulAssign<f32> for Vector4 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs;
    }
}

impl Mul for Vector4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.x * rhs.x,
            self.y * rhs.y,
            self.z * rhs.z,
            self.w * rhs.w,
        )
    }
}

impl MulAssign for Vector4 {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Div<f32> for Vector4 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs, self.w / rhs)
    }
}

impl DivAssign<f32> for Vector4 {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs;
    }
}

impl Div for Vector4 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self::new(
            self.x / rhs.x,
            self.y / rhs.y,
            self.z / rhs.z,
            self.w / rhs.w,
        )
    }
}

impl DivAssign for Vector4 {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl Neg for Vector4 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}

impl From<[f32; 4]> for Vector4 {
    fn from(values: [f32; 4]) -> Self {
        Self::from_array(values)
    }
}

impl From<Vector4> for [f32; 4] {
    fn from(vector: Vector4) -> Self {
        vector.to_array()
    }
}

impl Index<usize> for Vector4 {
    type Output = f32;

    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            _ => panic!("Vector4 index out of bounds: {index}"),
        }
    }
}

impl IndexMut<usize> for Vector4 {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            _ => panic!("Vector4 index out of bounds: {index}"),
        }
    }
}

impl fmt::Display for Vector4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {}, {})", self.x, self.y, self.z, self.w,)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    #[test]
    fn construction() {
        let v = Vector4::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 3.0);
        assert_eq!(v.w, 4.0);
    }

    #[test]
    fn default_is_zero() {
        assert_eq!(Vector4::default(), Vector4::ZERO);
    }

    #[test]
    fn constants() {
        assert_eq!(
            Vector4::X + Vector4::Y + Vector4::Z + Vector4::W,
            Vector4::ONE,
        );

        assert_eq!(-Vector4::X, Vector4::NEG_X);
        assert_eq!(-Vector4::Y, Vector4::NEG_Y);
        assert_eq!(-Vector4::Z, Vector4::NEG_Z);
        assert_eq!(-Vector4::W, Vector4::NEG_W);
    }

    #[test]
    fn splat() {
        assert_eq!(Vector4::splat(2.0), Vector4::new(2.0, 2.0, 2.0, 2.0),);
    }

    #[test]
    fn array_conversion() {
        let v = Vector4::from([1.0, 2.0, 3.0, 4.0]);

        assert_eq!(v.to_array(), [1.0, 2.0, 3.0, 4.0]);

        let array: [f32; 4] = v.into();

        assert_eq!(array, [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn vector2_conversion() {
        let v = Vector4::from_vector2(Vector2::new(1.0, 2.0), 3.0, 4.0);

        assert_eq!(v, Vector4::new(1.0, 2.0, 3.0, 4.0));
    }

    #[test]
    fn vector3_conversion() {
        let v = Vector4::from_vector3(Vector3::new(1.0, 2.0, 3.0), 4.0);

        assert_eq!(v, Vector4::new(1.0, 2.0, 3.0, 4.0));
    }

    #[test]
    fn vector2_swizzling() {
        let v = Vector4::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(v.xy(), Vector2::new(1.0, 2.0));
        assert_eq!(v.xz(), Vector2::new(1.0, 3.0));
        assert_eq!(v.xw(), Vector2::new(1.0, 4.0));
        assert_eq!(v.yz(), Vector2::new(2.0, 3.0));
        assert_eq!(v.yw(), Vector2::new(2.0, 4.0));
        assert_eq!(v.zw(), Vector2::new(3.0, 4.0));
    }

    #[test]
    fn vector3_swizzling() {
        let v = Vector4::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(v.xyz(), Vector3::new(1.0, 2.0, 3.0));
        assert_eq!(v.xyw(), Vector3::new(1.0, 2.0, 4.0));
        assert_eq!(v.xzw(), Vector3::new(1.0, 3.0, 4.0));
        assert_eq!(v.yzw(), Vector3::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn point_construction() {
        let p = Vector4::from_point(Vector3::new(1.0, 2.0, 3.0));

        assert_eq!(p, Vector4::new(1.0, 2.0, 3.0, 1.0));
        assert!(p.is_point());
        assert!(!p.is_direction());
    }

    #[test]
    fn direction_construction() {
        let d = Vector4::from_direction(Vector3::FORWARD);

        assert_eq!(d, Vector4::new(0.0, 0.0, -1.0, 0.0));
        assert!(d.is_direction());
        assert!(!d.is_point());
    }

    #[test]
    fn homogeneous_origin() {
        let origin = Vector4::from_point(Vector3::ZERO);

        assert_eq!(origin, Vector4::W);
        assert!(origin.is_point());
        assert_ne!(origin, Vector4::ZERO);
    }

    #[test]
    fn invalid_homogeneous_coordinates() {
        let v = Vector4::new(f32::NAN, 0.0, 0.0, 1.0);

        assert!(!v.is_point());
        assert!(!v.is_direction());
    }

    #[test]
    fn point_plus_direction() {
        let point = Vector4::from_point(Vector3::ONE);
        let direction = Vector4::from_direction(Vector3::X);

        let result = point + direction;

        assert!(result.is_point());
        assert_eq!(result.xyz(), Vector3::new(2.0, 1.0, 1.0));
    }

    #[test]
    fn point_minus_point() {
        let a = Vector4::from_point(Vector3::ONE);
        let b = Vector4::from_point(Vector3::ZERO);

        let result = a - b;

        assert!(result.is_direction());
        assert_eq!(result.xyz(), Vector3::ONE);
    }

    #[test]
    fn perspective_division() {
        let v = Vector4::new(2.0, 4.0, 6.0, 2.0);

        assert_eq!(v.perspective_divide(), Some(Vector3::new(1.0, 2.0, 3.0)),);
    }

    #[test]
    fn perspective_division_negative_w() {
        let v = Vector4::new(-2.0, -4.0, -6.0, -2.0);

        assert_eq!(v.perspective_divide(), Some(Vector3::new(1.0, 2.0, 3.0)),);
    }

    #[test]
    fn perspective_division_zero_w() {
        assert!(Vector4::X.perspective_divide().is_none());
        assert!(Vector4::ZERO.perspective_divide().is_none());
    }

    #[test]
    fn perspective_division_non_finite() {
        let v = Vector4::new(1.0, 2.0, 3.0, f32::NAN);

        assert!(v.perspective_divide().is_none());
    }

    #[test]
    fn perspective_division_overflow() {
        let v = Vector4::new(f32::MAX, 0.0, 0.0, 0.5);

        assert!(v.perspective_divide().is_none());
    }

    #[test]
    fn homogenization() {
        let v = Vector4::new(2.0, 4.0, 6.0, 2.0);

        let result = v.homogenized().unwrap();

        assert!(result.is_point());
        assert_eq!(result, Vector4::new(1.0, 2.0, 3.0, 1.0));
    }

    #[test]
    fn invalid_homogenization() {
        assert!(Vector4::X.homogenized().is_none());
    }

    #[test]
    fn addition() {
        assert_eq!(
            Vector4::new(1.0, 2.0, 3.0, 4.0) + Vector4::new(5.0, 6.0, 7.0, 8.0),
            Vector4::new(6.0, 8.0, 10.0, 12.0),
        );
    }

    #[test]
    fn subtraction() {
        assert_eq!(
            Vector4::new(5.0, 6.0, 7.0, 8.0) - Vector4::new(1.0, 2.0, 3.0, 4.0),
            Vector4::splat(4.0),
        );
    }

    #[test]
    fn scalar_multiplication() {
        let v = Vector4::new(1.0, 2.0, 3.0, 4.0);
        let expected = Vector4::new(2.0, 4.0, 6.0, 8.0);

        assert_eq!(v * 2.0, expected);
        assert_eq!(2.0 * v, expected);
    }

    #[test]
    fn component_multiplication() {
        assert_eq!(
            Vector4::new(1.0, 2.0, 3.0, 4.0) * Vector4::new(5.0, 6.0, 7.0, 8.0),
            Vector4::new(5.0, 12.0, 21.0, 32.0),
        );
    }

    #[test]
    fn scalar_division() {
        assert_eq!(
            Vector4::new(2.0, 4.0, 6.0, 8.0) / 2.0,
            Vector4::new(1.0, 2.0, 3.0, 4.0),
        );
    }

    #[test]
    fn component_division() {
        assert_eq!(
            Vector4::new(5.0, 12.0, 21.0, 32.0) / Vector4::new(5.0, 6.0, 7.0, 8.0),
            Vector4::new(1.0, 2.0, 3.0, 4.0),
        );
    }

    #[test]
    fn assignment_operations() {
        let mut v = Vector4::ONE;

        v += Vector4::ONE;
        v *= 3.0;
        v -= Vector4::ONE;
        v /= 5.0;

        assert_eq!(v, Vector4::ONE);

        v *= Vector4::new(2.0, 3.0, 4.0, 5.0);
        v /= Vector4::new(2.0, 3.0, 4.0, 5.0);

        assert_eq!(v, Vector4::ONE);
    }

    #[test]
    fn negation() {
        assert_eq!(-Vector4::ONE, Vector4::splat(-1.0),);
    }

    #[test]
    fn dot_product() {
        let a = Vector4::new(1.0, 2.0, 3.0, 4.0);
        let b = Vector4::new(5.0, 6.0, 7.0, 8.0);

        assert_eq!(a.dot(b), 70.0);
        assert_eq!(Vector4::X.dot(Vector4::W), 0.0);
    }

    #[test]
    fn length() {
        let v = Vector4::ONE;

        assert_eq!(v.length_squared(), 4.0);
        assert!((v.length() - 2.0).abs() <= EPSILON);
    }

    #[test]
    fn distance() {
        let a = Vector4::ZERO;
        let b = Vector4::ONE;

        assert_eq!(a.distance_squared(b), 4.0);
        assert!((a.distance(b) - 2.0).abs() <= EPSILON);
    }

    #[test]
    fn normalization() {
        let v = Vector4::ONE.normalized();

        assert!(v.approx_eq(Vector4::splat(0.5), EPSILON));
        assert!((v.length() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn zero_normalization() {
        assert!(Vector4::ZERO.try_normalized().is_none());
        assert_eq!(Vector4::ZERO.normalized(), Vector4::ZERO);
    }

    #[test]
    fn non_finite_normalization() {
        assert!(Vector4::splat(f32::INFINITY).try_normalized().is_none());

        assert!(Vector4::splat(f32::NAN).try_normalized().is_none());
    }

    #[test]
    fn large_vector_normalization() {
        let v = Vector4::splat(f32::MAX).normalized();

        assert!(v.is_finite());
        assert!((v.length() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn small_vector_normalization() {
        let v = Vector4::splat(f32::MIN_POSITIVE).normalized();

        assert!((v.length() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn interpolation() {
        let a = Vector4::ZERO;
        let b = Vector4::splat(10.0);

        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.5), Vector4::splat(5.0));
        assert_eq!(a.lerp(b, 2.0), Vector4::splat(20.0));
    }

    #[test]
    fn min_and_max() {
        let a = Vector4::new(1.0, 5.0, 3.0, 8.0);
        let b = Vector4::new(3.0, 2.0, 4.0, 6.0);

        assert_eq!(a.min(b), Vector4::new(1.0, 2.0, 3.0, 6.0));
        assert_eq!(a.max(b), Vector4::new(3.0, 5.0, 4.0, 8.0));
    }

    #[test]
    fn component_operations() {
        let v = Vector4::new(-1.25, 2.75, -3.5, 4.25);

        assert_eq!(v.abs(), Vector4::new(1.25, 2.75, 3.5, 4.25),);

        assert_eq!(v.floor(), Vector4::new(-2.0, 2.0, -4.0, 4.0),);

        assert_eq!(v.ceil(), Vector4::new(-1.0, 3.0, -3.0, 5.0),);

        assert_eq!(v.round(), Vector4::new(-1.0, 3.0, -4.0, 4.0),);
    }

    #[test]
    fn validation() {
        assert!(Vector4::ONE.is_finite());

        assert!(!Vector4::new(0.0, 0.0, 0.0, f32::INFINITY).is_finite());

        assert!(Vector4::new(0.0, 0.0, 0.0, f32::NAN).is_nan());

        assert!(!Vector4::ZERO.is_nan());
    }

    #[test]
    fn approximate_equality() {
        assert!(Vector4::ONE.approx_eq(Vector4::new(1.0, 1.0, 1.0, 1.00001), 0.001,));

        assert!(!Vector4::ONE.approx_eq(Vector4::ZERO, EPSILON));
        assert!(!Vector4::ONE.approx_eq(Vector4::ONE, -1.0));
        assert!(!Vector4::ONE.approx_eq(Vector4::ONE, f32::NAN));
    }

    #[test]
    fn indexing() {
        let mut v = Vector4::new(1.0, 2.0, 3.0, 4.0);

        assert_eq!(v[0], 1.0);
        assert_eq!(v[1], 2.0);
        assert_eq!(v[2], 3.0);
        assert_eq!(v[3], 4.0);

        v[3] = 5.0;

        assert_eq!(v.w, 5.0);
    }

    #[test]
    #[should_panic(expected = "Vector4 index out of bounds")]
    fn invalid_index() {
        let _ = Vector4::ZERO[4];
    }

    #[test]
    fn display() {
        assert_eq!(Vector4::new(1.0, 2.0, 3.0, 4.0).to_string(), "(1, 2, 3, 4)",);
    }
}
