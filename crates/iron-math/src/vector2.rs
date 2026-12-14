use std::{
    fmt,
    ops::{
        Add, AddAssign,
        Sub, SubAssign,
        Mul, MulAssign,
        Div, DivAssign,
        Neg,
        Index, IndexMut,
    },
};


#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32
}


impl Vector2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0);
    pub const X: Self = Self::new(1.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0);
    pub const NEG_X: Self = Self::new(-1.0, 0.0);
    pub const NEG_Y: Self = Self::new(0.0, -1.0);


    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }


    pub const fn splat(value: f32) -> Self {
        Self::new(value, value)
    }


    pub const fn from_array(values: [f32; 2]) -> Self {
        Self::new(values[0], values[1])
    }


    pub const fn to_array(self) -> [f32; 2] {
        [self.x, self.y]
    }


    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }


    pub fn cross(self, other: Self) -> f32 {
        self.x * other.y - self.y * other.x
    }


    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }


    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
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

        let scale = self.x.abs().max(self.y.abs());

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


    pub fn rotate(self, angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();

        Self::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }


    pub fn perpendicular(self) -> Self {
        Self::new(-self.y, self.x)
    }


    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }


    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }


    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }


    pub fn floor(self) -> Self {
        Self::new(self.x.floor(), self.y.floor())
    }


    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil())
    }


    pub fn round(self) -> Self {
        Self::new(self.x.round(), self.y.round())
    }

    
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }


    pub fn is_nan(self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }


    pub fn approx_eq(self, other: Self, epsilon: f32) -> bool {
        if !epsilon.is_finite() || epsilon < 0.0 {
            return false;
        }

        if !self.is_finite() || !other.is_finite() {
            return false;
        }

        (self.x - other.x).abs() <= epsilon && (self.y - other.y).abs() <= epsilon
    }
}


impl Add for Vector2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}


impl AddAssign for Vector2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}


impl Sub for Vector2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}


impl SubAssign for Vector2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}


impl Mul<f32> for Vector2 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}


impl Mul<Vector2> for f32 {
    type Output = Vector2;

    fn mul(self, rhs: Vector2) -> Vector2 {
        rhs * self
    }
}


impl MulAssign<f32> for Vector2 {
    fn mul_assign(&mut self, rhs: f32) {
        *self = *self * rhs;
    }
}


impl Mul for Vector2 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::new(self.x * rhs.x, self.y * rhs.y)
    }
}


impl MulAssign for Vector2 {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}


impl Div<f32> for Vector2 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs)
    }
}


impl DivAssign<f32> for Vector2 {
    fn div_assign(&mut self, rhs: f32) {
        *self = *self / rhs;
    }
}


impl Div for Vector2 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self::new(self.x / rhs.x, self.y / rhs.y)
    }
}


impl DivAssign for Vector2 {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}


impl Neg for Vector2 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}


impl From<[f32; 2]> for Vector2 {
    fn from(values: [f32; 2]) -> Self {
        Self::from_array(values)
    }
}


impl From<Vector2> for [f32; 2] {
    fn from(vector: Vector2) -> Self {
        vector.to_array()
    }
}


impl Index<usize> for Vector2 {
    type Output = f32;

    fn index(&self, index: usize) -> &f32 {
        match index {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("Vector2 index out of bounds: {index}"),
        }
    }
}


impl IndexMut<usize> for Vector2 {
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            _ => panic!("Vector2 index out of bounds: {index}"),
        }
    }
}


impl fmt::Display for Vector2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    const EPSILON: f32 = 1e-6;


    #[test]
    fn construction() {
        let v = Vector2::new(2.0, 3.0);

        assert_eq!(v.x, 2.0);
        assert_eq!(v.y, 3.0);
    }


    #[test]
    fn default_is_zero() {
        assert_eq!(Vector2::default(), Vector2::ZERO);
    }


    #[test]
    fn splat() {
        assert_eq!(Vector2::splat(4.0), Vector2::new(4.0, 4.0));
    }


    #[test]
    fn array_conversion() {
        let v = Vector2::from([2.0, 3.0]);

        assert_eq!(v.to_array(), [2.0, 3.0]);

        let array: [f32; 2] = v.into();

        assert_eq!(array, [2.0, 3.0]);
    }


    #[test]
    fn addition() {
        assert_eq!(Vector2::new(1.0, 2.0) + Vector2::new(3.0, 4.0), Vector2::new(4.0, 6.0));
    }


    #[test]
    fn subtraction() {
        assert_eq!(Vector2::new(5.0, 7.0) - Vector2::new(2.0, 3.0), Vector2::new(3.0, 4.0));
    }


    #[test]
    fn scalar_multiplication() {
        let v = Vector2::new(2.0, 3.0);

        assert_eq!(v * 2.0, Vector2::new(4.0, 6.0));
        assert_eq!(2.0 * v, Vector2::new(4.0, 6.0));
    }


    #[test]
    fn component_multiplication() {
        assert_eq!(Vector2::new(2.0, 3.0) * Vector2::new(4.0, 5.0), Vector2::new(8.0, 15.0));
    }


    #[test]
    fn scalar_division() {
        assert_eq!(Vector2::new(4.0, 6.0) / 2.0, Vector2::new(2.0, 3.0));
    }


    #[test]
    fn component_division() {
        assert_eq!(Vector2::new(8.0, 15.0) / Vector2::new(2.0, 3.0), Vector2::new(4.0, 5.0));
    }


    #[test]
    fn assignment_operations() {
        let mut v = Vector2::ONE;

        v += Vector2::ONE;
        v *= 3.0;
        v -= Vector2::ONE;
        v /= 5.0;

        assert_eq!(v, Vector2::ONE);

        v *= Vector2::new(2.0, 3.0);
        v /= Vector2::new(2.0, 3.0);

        assert_eq!(v, Vector2::ONE);
    }


    #[test]
    fn negation() {
        assert_eq!(-Vector2::X, Vector2::NEG_X);
        assert_eq!(-Vector2::Y, Vector2::NEG_Y);
    }


    #[test]
    fn dot_product() {
        assert_eq!(Vector2::X.dot(Vector2::Y), 0.0);
        assert_eq!(Vector2::X.dot(Vector2::X), 1.0);
        assert_eq!(Vector2::X.dot(Vector2::NEG_X), -1.0);
    }


    #[test]
    fn cross_product() {
        assert_eq!(Vector2::X.cross(Vector2::Y), 1.0);
        assert_eq!(Vector2::Y.cross(Vector2::X), -1.0);
        assert_eq!(Vector2::X.cross(Vector2::X), 0.0);
    }


    #[test]
    fn length() {
        let v = Vector2::new(3.0, 4.0);

        assert_eq!(v.length_squared(), 25.0);
        assert!((v.length() - 5.0).abs() <= EPSILON);
    }


    #[test]
    fn distance() {
        let a = Vector2::new(1.0, 2.0);
        let b = Vector2::new(4.0, 6.0);

        assert_eq!(a.distance_squared(b), 25.0);
        assert!((a.distance(b) - 5.0).abs() <= EPSILON);
    }


    #[test]
    fn normalization() {
        let v = Vector2::new(3.0, 4.0).normalized();

        assert!(v.approx_eq(Vector2::new(0.6, 0.8), EPSILON));
        assert!((v.length() - 1.0).abs() <= EPSILON);
    }


    #[test]
    fn zero_normalization() {
        assert!(Vector2::ZERO.try_normalized().is_none());
        assert_eq!(Vector2::ZERO.normalized(), Vector2::ZERO);
    }


    #[test]
    fn non_finite_normalization() {
        assert!(Vector2::new(f32::NAN, 1.0).try_normalized().is_none());
        assert!(Vector2::new(f32::INFINITY, 1.0).try_normalized().is_none());
    }


    #[test]
    fn large_vector_normalization() {
        let v = Vector2::splat(f32::MAX).normalized();

        assert!(v.is_finite());
        assert!((v.length() - 1.0).abs() <= EPSILON);
    }


    #[test]
    fn small_vector_normalization() {
        let v = Vector2::splat(f32::MIN_POSITIVE).normalized();

        assert!((v.length() - 1.0).abs() <= EPSILON);
    }


    #[test]
    fn interpolation() {
        let a = Vector2::ZERO;
        let b = Vector2::new(10.0, 20.0);

        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.5), Vector2::new(5.0, 10.0));
        assert_eq!(a.lerp(b, 2.0), Vector2::new(20.0, 40.0));
    }


    #[test]
    fn rotation() {
        let v = Vector2::X.rotate(FRAC_PI_2);

        assert!(v.approx_eq(Vector2::Y, EPSILON));
    }


    #[test]
    fn perpendicular() {
        let v = Vector2::new(3.0, 4.0);
        let perpendicular = v.perpendicular();

        assert_eq!(perpendicular, Vector2::new(-4.0, 3.0));
        assert_eq!(v.dot(perpendicular), 0.0);
    }


    #[test]
    fn min_and_max() {
        let a = Vector2::new(1.0, 5.0);
        let b = Vector2::new(3.0, 2.0);

        assert_eq!(a.min(b), Vector2::new(1.0, 2.0));
        assert_eq!(a.max(b), Vector2::new(3.0, 5.0));
    }


    #[test]
    fn component_operations() {
        let v = Vector2::new(-1.25, 2.75);

        assert_eq!(v.abs(), Vector2::new(1.25, 2.75));
        assert_eq!(v.floor(), Vector2::new(-2.0, 2.0));
        assert_eq!(v.ceil(), Vector2::new(-1.0, 3.0));
        assert_eq!(v.round(), Vector2::new(-1.0, 3.0));
    }


    #[test]
    fn validation() {
        assert!(Vector2::ONE.is_finite());

        assert!(!Vector2::new(f32::INFINITY, 0.0).is_finite());

        assert!(Vector2::new(f32::NAN, 0.0).is_nan());
        assert!(!Vector2::ZERO.is_nan());
    }


    #[test]
    fn approximate_equality() {
        assert!(Vector2::ONE.approx_eq(Vector2::new(1.00001, 1.0), 0.001));

        assert!(!Vector2::ONE.approx_eq(Vector2::ZERO, EPSILON));
        assert!(!Vector2::ONE.approx_eq(Vector2::ONE, -1.0));
        assert!(!Vector2::ONE.approx_eq(Vector2::ONE, f32::NAN));
    }


    #[test]
    fn indexing() {
        let mut v = Vector2::new(2.0, 3.0);

        assert_eq!(v[0], 2.0);
        assert_eq!(v[1], 3.0);

        v[0] = 5.0;

        assert_eq!(v.x, 5.0);
    }


    #[test]
    #[should_panic(expected = "Vector2 index out of bounds")]
    fn invalid_index() {
        let _ = Vector2::ZERO[2];
    }


    #[test]
    fn display() {
        assert_eq!(Vector2::new(2.0, 3.0).to_string(), "(2, 3)");
    }
}