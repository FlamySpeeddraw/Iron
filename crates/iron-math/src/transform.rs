use std::fmt;

use super::{Matrix3, Matrix4, Quaternion, Vector3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: Vector3,
    pub rotation: Quaternion,
    pub scale: Vector3,
}

impl Transform {
    pub const IDENTITY: Self = Self::new(Vector3::ZERO, Quaternion::IDENTITY, Vector3::ONE);

    pub const fn new(position: Vector3, rotation: Quaternion, scale: Vector3) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }

    pub const fn from_position(position: Vector3) -> Self {
        Self::new(position, Quaternion::IDENTITY, Vector3::ONE)
    }

    pub const fn from_rotation(rotation: Quaternion) -> Self {
        Self::new(Vector3::ZERO, rotation, Vector3::ONE)
    }

    pub const fn from_scale(scale: Vector3) -> Self {
        Self::new(Vector3::ZERO, Quaternion::IDENTITY, scale)
    }

    pub fn from_matrix(matrix: Matrix4) -> Option<Self> {
        if !matrix.is_finite() || !matrix.is_affine() {
            return None;
        }

        let position = Vector3::new(matrix.w_axis.x, matrix.w_axis.y, matrix.w_axis.z);

        let linear = matrix.to_matrix3();

        let mut scale = Vector3::new(
            linear.x_axis.length(),
            linear.y_axis.length(),
            linear.z_axis.length(),
        );

        if !scale.is_finite() || scale.x == 0.0 || scale.y == 0.0 || scale.z == 0.0 {
            return None;
        }

        let mut x = linear.x_axis.try_normalized()?;
        let y = linear.y_axis.try_normalized()?;
        let z = linear.z_axis.try_normalized()?;

        let determinant = x.dot(y.cross(z));

        if determinant < 0.0 {
            scale.x = -scale.x;
            x = -x;
        }

        let rotation = Quaternion::from_matrix3(Matrix3::from_cols(x, y, z))?;

        Some(Self::new(position, rotation, scale))
    }

    pub fn to_matrix(self) -> Matrix4 {
        Matrix4::from_translation(self.position)
            * self.rotation.to_matrix4()
            * Matrix4::from_scale(self.scale)
    }

    pub fn try_inverse_matrix(self) -> Option<Matrix4> {
        if !self.is_invertible() {
            return None;
        }

        let rotation = self.rotation.try_normalized()?;
        let inverse_scale = Vector3::ONE / self.scale;

        if !inverse_scale.is_finite() {
            return None;
        }

        let matrix = Matrix4::from_scale(inverse_scale)
            * rotation.conjugate().to_matrix4()
            * Matrix4::from_translation(-self.position);

        matrix.is_finite().then_some(matrix)
    }

    pub fn try_normal_matrix(self) -> Option<Matrix3> {
        if !self.is_invertible() {
            return None;
        }

        let inverse_scale = Vector3::ONE / self.scale;

        if !inverse_scale.is_finite() {
            return None;
        }

        let matrix = self.rotation.to_matrix3() * Matrix3::from_scale(inverse_scale);

        matrix.is_finite().then_some(matrix)
    }

    pub fn translate(&mut self, translation: Vector3) {
        self.position += translation;
    }

    pub fn translate_local(&mut self, translation: Vector3) {
        self.position += self.rotation * translation;
    }

    pub fn rotate(&mut self, rotation: Quaternion) {
        self.rotation = (rotation.normalized() * self.rotation.normalized()).normalized();
    }

    pub fn rotate_local(&mut self, rotation: Quaternion) {
        self.rotation = (self.rotation.normalized() * rotation.normalized()).normalized();
    }

    pub fn rotate_around(&mut self, pivot: Vector3, rotation: Quaternion) {
        let rotation = rotation.normalized();

        self.position = pivot + rotation * (self.position - pivot);

        self.rotate(rotation);
    }

    pub fn rotate_x(&mut self, angle: f32) {
        self.rotate_local(Quaternion::from_rotation_x(angle));
    }

    pub fn rotate_y(&mut self, angle: f32) {
        self.rotate_local(Quaternion::from_rotation_y(angle));
    }

    pub fn rotate_z(&mut self, angle: f32) {
        self.rotate_local(Quaternion::from_rotation_z(angle));
    }

    pub fn scale_by(&mut self, scale: Vector3) {
        self.scale *= scale;
    }

    pub fn forward(self) -> Vector3 {
        self.rotation * -Vector3::Z
    }

    pub fn backward(self) -> Vector3 {
        self.rotation * Vector3::Z
    }

    pub fn right(self) -> Vector3 {
        self.rotation * Vector3::X
    }

    pub fn left(self) -> Vector3 {
        self.rotation * -Vector3::X
    }

    pub fn up(self) -> Vector3 {
        self.rotation * Vector3::Y
    }

    pub fn down(self) -> Vector3 {
        self.rotation * -Vector3::Y
    }

    pub fn look_at(&mut self, target: Vector3, up: Vector3) -> bool {
        self.look_to(target - self.position, up)
    }

    pub fn look_to(&mut self, direction: Vector3, up: Vector3) -> bool {
        let Some(forward) = direction.try_normalized() else {
            return false;
        };

        let Some(up) = up.try_normalized() else {
            return false;
        };

        let cross = forward.cross(up);

        if cross.length_squared() <= 1e-12 {
            return false;
        }

        let Some(right) = cross.try_normalized() else {
            return false;
        };

        let corrected_up = right.cross(forward);

        let matrix = Matrix3::from_cols(right, corrected_up, -forward);

        let Some(rotation) = Quaternion::from_matrix3(matrix) else {
            return false;
        };

        self.rotation = rotation;

        true
    }

    pub fn transform_point(self, point: Vector3) -> Vector3 {
        self.position + self.rotation * (self.scale * point)
    }

    pub fn transform_vector(self, vector: Vector3) -> Vector3 {
        self.rotation * (self.scale * vector)
    }

    pub fn transform_direction(self, direction: Vector3) -> Vector3 {
        self.rotation * direction
    }

    pub fn transform_normal(self, normal: Vector3) -> Option<Vector3> {
        let matrix = self.try_normal_matrix()?;

        (matrix * normal).try_normalized()
    }

    pub fn inverse_transform_point(self, point: Vector3) -> Option<Vector3> {
        self.inverse_transform_vector(point - self.position)
    }

    pub fn inverse_transform_vector(self, vector: Vector3) -> Option<Vector3> {
        if !self.is_invertible() {
            return None;
        }

        let rotation = self.rotation.try_normalized()?;

        let result = (rotation.conjugate() * vector) / self.scale;

        result.is_finite().then_some(result)
    }

    pub fn inverse_transform_direction(self, direction: Vector3) -> Option<Vector3> {
        let rotation = self.rotation.try_normalized()?;

        let result = rotation.conjugate() * direction;

        result.is_finite().then_some(result)
    }

    pub fn compose(self, child: Self) -> Matrix4 {
        self.to_matrix() * child.to_matrix()
    }

    pub fn try_compose(self, child: Self) -> Option<Self> {
        if !self.is_valid() || !child.is_valid() {
            return None;
        }

        Self::from_matrix(self.compose(child))
    }

    pub fn interpolate(self, other: Self, t: f32) -> Option<Self> {
        if !t.is_finite() || !self.is_valid() || !other.is_valid() {
            return None;
        }

        let result = Self::new(
            self.position.lerp(other.position, t),
            self.rotation.slerp(other.rotation, t)?,
            self.scale.lerp(other.scale, t),
        );

        result.is_valid().then_some(result)
    }

    pub fn is_finite(self) -> bool {
        self.position.is_finite() && self.rotation.is_finite() && self.scale.is_finite()
    }

    pub fn is_valid(self) -> bool {
        self.is_finite() && self.rotation.try_normalized().is_some()
    }

    pub fn is_invertible(self) -> bool {
        self.is_valid() && self.scale.x != 0.0 && self.scale.y != 0.0 && self.scale.z != 0.0
    }

    pub fn approx_eq(self, other: Self, epsilon: f32) -> bool {
        self.position.approx_eq(other.position, epsilon)
            && self.rotation.rotation_eq(other.rotation, epsilon)
            && self.scale.approx_eq(other.scale, epsilon)
    }

    pub fn reset(&mut self) {
        *self = Self::IDENTITY;
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl From<Transform> for Matrix4 {
    fn from(transform: Transform) -> Self {
        transform.to_matrix()
    }
}

impl fmt::Display for Transform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Transform(position: {}, rotation: {}, scale: {})",
            self.position, self.rotation, self.scale,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    const EPSILON: f32 = 1e-5;

    #[test]
    fn default_is_identity() {
        assert_eq!(Transform::default(), Transform::IDENTITY);
    }

    #[test]
    fn construction() {
        let transform = Transform::new(Vector3::ONE, Quaternion::IDENTITY, Vector3::splat(2.0));

        assert_eq!(transform.position, Vector3::ONE);
        assert_eq!(transform.rotation, Quaternion::IDENTITY);
        assert_eq!(transform.scale, Vector3::splat(2.0));
    }

    #[test]
    fn identity_matrix() {
        assert_eq!(Transform::IDENTITY.to_matrix(), Matrix4::IDENTITY,);
    }

    #[test]
    fn position_constructor() {
        let position = Vector3::new(1.0, 2.0, 3.0);

        let transform = Transform::from_position(position);

        assert_eq!(transform.position, position);
        assert_eq!(transform.rotation, Quaternion::IDENTITY);
        assert_eq!(transform.scale, Vector3::ONE);
    }

    #[test]
    fn rotation_constructor() {
        let rotation = Quaternion::from_rotation_y(0.75);

        let transform = Transform::from_rotation(rotation);

        assert_eq!(transform.position, Vector3::ZERO);
        assert_eq!(transform.rotation, rotation);
        assert_eq!(transform.scale, Vector3::ONE);
    }

    #[test]
    fn scale_constructor() {
        let scale = Vector3::new(2.0, 3.0, 4.0);

        let transform = Transform::from_scale(scale);

        assert_eq!(transform.position, Vector3::ZERO);
        assert_eq!(transform.rotation, Quaternion::IDENTITY);
        assert_eq!(transform.scale, scale);
    }

    #[test]
    fn translation_matrix() {
        let position = Vector3::new(1.0, 2.0, 3.0);

        let transform = Transform::from_position(position);

        assert_eq!(transform.to_matrix(), Matrix4::from_translation(position),);
    }

    #[test]
    fn trs_matrix() {
        let transform = Transform::new(
            Vector3::new(1.0, 2.0, 3.0),
            Quaternion::from_rotation_y(0.75),
            Vector3::new(2.0, 3.0, 4.0),
        );

        let expected = Matrix4::from_translation(transform.position)
            * transform.rotation.to_matrix4()
            * Matrix4::from_scale(transform.scale);

        assert!(transform.to_matrix().approx_eq(expected, EPSILON));
    }

    #[test]
    fn matrix_round_trip() {
        let original = Transform::new(
            Vector3::new(1.0, 2.0, 3.0),
            Quaternion::from_euler_xyz(0.3, 0.5, 0.7),
            Vector3::new(2.0, 3.0, 4.0),
        );

        let restored = Transform::from_matrix(original.to_matrix()).unwrap();

        assert!(original.approx_eq(restored, EPSILON));
    }

    #[test]
    fn negative_scale_round_trip() {
        let original = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_y(0.75),
            Vector3::new(2.0, -3.0, 4.0),
        );

        let matrix = original.to_matrix();

        let restored = Transform::from_matrix(matrix).unwrap();

        assert!(restored.to_matrix().approx_eq(matrix, EPSILON));
    }

    #[test]
    fn zero_scale_decomposition() {
        let transform = Transform::from_scale(Vector3::new(1.0, 0.0, 1.0));

        assert!(Transform::from_matrix(transform.to_matrix()).is_none());
    }

    #[test]
    fn perspective_decomposition() {
        let matrix = Matrix4::perspective(FRAC_PI_2, 1.0, 0.1, 100.0).unwrap();

        assert!(Transform::from_matrix(matrix).is_none());
    }

    #[test]
    fn inverse_matrix() {
        let transform = Transform::new(
            Vector3::new(1.0, 2.0, 3.0),
            Quaternion::from_euler_xyz(0.3, 0.5, 0.7),
            Vector3::new(2.0, 3.0, 4.0),
        );

        let matrix = transform.to_matrix();
        let inverse = transform.try_inverse_matrix().unwrap();

        assert!((matrix * inverse).approx_eq(Matrix4::IDENTITY, EPSILON));

        assert!((inverse * matrix).approx_eq(Matrix4::IDENTITY, EPSILON));
    }

    #[test]
    fn global_translation() {
        let mut transform = Transform::IDENTITY;

        transform.rotate_y(FRAC_PI_2);
        transform.translate(Vector3::X);

        assert_eq!(transform.position, Vector3::X);
    }

    #[test]
    fn local_translation() {
        let mut transform = Transform::IDENTITY;

        transform.rotate_y(FRAC_PI_2);
        transform.translate_local(-Vector3::Z);

        assert!(transform.position.approx_eq(-Vector3::X, EPSILON));
    }

    #[test]
    fn local_translation_ignores_scale() {
        let mut transform = Transform::from_scale(Vector3::splat(5.0));

        transform.translate_local(Vector3::X);

        assert_eq!(transform.position, Vector3::X);
    }

    #[test]
    fn global_rotation() {
        let initial = Quaternion::from_rotation_y(0.75);
        let delta = Quaternion::from_rotation_x(0.5);

        let mut transform = Transform::from_rotation(initial);

        transform.rotate(delta);

        assert!(transform.rotation.rotation_eq(delta * initial, EPSILON,));
    }

    #[test]
    fn local_rotation() {
        let initial = Quaternion::from_rotation_y(0.75);
        let delta = Quaternion::from_rotation_x(0.5);

        let mut transform = Transform::from_rotation(initial);

        transform.rotate_local(delta);

        assert!(transform.rotation.rotation_eq(initial * delta, EPSILON,));
    }

    #[test]
    fn rotate_around() {
        let mut transform = Transform::from_position(Vector3::X);

        transform.rotate_around(Vector3::ZERO, Quaternion::from_rotation_z(FRAC_PI_2));

        assert!(transform.position.approx_eq(Vector3::Y, EPSILON));

        assert!(transform.right().approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn scale_by() {
        let mut transform = Transform::IDENTITY;

        transform.scale_by(Vector3::new(2.0, 3.0, 4.0));
        transform.scale_by(Vector3::splat(2.0));

        assert_eq!(transform.scale, Vector3::new(4.0, 6.0, 8.0),);
    }

    #[test]
    fn identity_directions() {
        let transform = Transform::IDENTITY;

        assert_eq!(transform.forward(), -Vector3::Z);
        assert_eq!(transform.backward(), Vector3::Z);
        assert_eq!(transform.right(), Vector3::X);
        assert_eq!(transform.left(), -Vector3::X);
        assert_eq!(transform.up(), Vector3::Y);
        assert_eq!(transform.down(), -Vector3::Y);
    }

    #[test]
    fn rotated_directions() {
        let transform = Transform::from_rotation(Quaternion::from_rotation_y(FRAC_PI_2));

        assert!(transform.forward().approx_eq(-Vector3::X, EPSILON));

        assert!(transform.right().approx_eq(-Vector3::Z, EPSILON));

        assert!(transform.up().approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn look_at() {
        let mut transform = Transform::from_position(Vector3::new(0.0, 0.0, 5.0));

        assert!(transform.look_at(Vector3::ZERO, Vector3::Y));

        assert!(transform.forward().approx_eq(-Vector3::Z, EPSILON));
    }

    #[test]
    fn look_to() {
        let mut transform = Transform::IDENTITY;

        assert!(transform.look_to(Vector3::X, Vector3::Y));

        assert!(transform.forward().approx_eq(Vector3::X, EPSILON));

        assert!(transform.up().approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn invalid_look_to() {
        let mut transform = Transform::IDENTITY;

        assert!(!transform.look_to(Vector3::ZERO, Vector3::Y));

        assert!(!transform.look_to(Vector3::Y, Vector3::Y));

        assert!(!transform.look_to(Vector3::X, Vector3::ZERO));

        assert_eq!(transform, Transform::IDENTITY);
    }

    #[test]
    fn transform_point() {
        let transform = Transform::new(
            Vector3::new(1.0, 2.0, 3.0),
            Quaternion::from_rotation_z(FRAC_PI_2),
            Vector3::splat(2.0),
        );

        let result = transform.transform_point(Vector3::X);

        assert!(result.approx_eq(Vector3::new(1.0, 4.0, 3.0), EPSILON,));
    }

    #[test]
    fn transform_vector() {
        let transform = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_z(FRAC_PI_2),
            Vector3::splat(2.0),
        );

        let result = transform.transform_vector(Vector3::X);

        assert!(result.approx_eq(Vector3::Y * 2.0, EPSILON));
    }

    #[test]
    fn transform_direction() {
        let transform = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_z(FRAC_PI_2),
            Vector3::splat(2.0),
        );

        let result = transform.transform_direction(Vector3::X);

        assert!(result.approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn normal_matrix() {
        let transform = Transform::from_scale(Vector3::new(2.0, 4.0, 8.0));

        let expected = Matrix3::from_scale(Vector3::new(0.5, 0.25, 0.125));

        assert!(
            transform
                .try_normal_matrix()
                .unwrap()
                .approx_eq(expected, EPSILON)
        );
    }

    #[test]
    fn normal_remains_perpendicular() {
        let transform = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_y(0.75),
            Vector3::new(2.0, 4.0, 1.0),
        );

        let tangent = Vector3::new(1.0, 1.0, 0.0);
        let normal = Vector3::new(-1.0, 1.0, 0.0);

        let tangent = transform.transform_vector(tangent);
        let normal = transform.transform_normal(normal).unwrap();

        assert!(tangent.dot(normal).abs() <= EPSILON);
        assert!((normal.length() - 1.0).abs() <= EPSILON);
    }

    #[test]
    fn inverse_point_round_trip() {
        let transform = Transform::new(
            Vector3::new(3.0, 2.0, 1.0),
            Quaternion::from_euler_xyz(0.3, 0.5, 0.7),
            Vector3::new(2.0, 3.0, 4.0),
        );

        let local = Vector3::new(4.0, 5.0, 6.0);
        let world = transform.transform_point(local);

        let restored = transform.inverse_transform_point(world).unwrap();

        assert!(restored.approx_eq(local, EPSILON));
    }

    #[test]
    fn inverse_vector_round_trip() {
        let transform = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_y(0.75),
            Vector3::new(2.0, 3.0, 4.0),
        );

        let local = Vector3::new(1.0, 2.0, 3.0);
        let world = transform.transform_vector(local);

        let restored = transform.inverse_transform_vector(world).unwrap();

        assert!(restored.approx_eq(local, EPSILON));
    }

    #[test]
    fn inverse_direction_round_trip() {
        let transform = Transform::from_rotation(Quaternion::from_rotation_y(0.75));

        let local = Vector3::X;
        let world = transform.transform_direction(local);

        let restored = transform.inverse_transform_direction(world).unwrap();

        assert!(restored.approx_eq(local, EPSILON));
    }

    #[test]
    fn singular_transform() {
        let transform = Transform::from_scale(Vector3::new(1.0, 0.0, 1.0));

        assert!(transform.is_valid());
        assert!(!transform.is_invertible());
        assert!(transform.try_inverse_matrix().is_none());
        assert!(transform.try_normal_matrix().is_none());

        assert!(transform.inverse_transform_point(Vector3::ONE).is_none());
    }

    #[test]
    fn composition() {
        let parent = Transform::from_position(Vector3::new(5.0, 0.0, 0.0));

        let child = Transform::from_position(Vector3::new(0.0, 2.0, 0.0));

        let world = parent.try_compose(child).unwrap();

        assert!(
            world
                .position
                .approx_eq(Vector3::new(5.0, 2.0, 0.0), EPSILON,)
        );
    }

    #[test]
    fn rotated_parent() {
        let parent = Transform::from_rotation(Quaternion::from_rotation_z(FRAC_PI_2));

        let child = Transform::from_position(Vector3::X);

        let world = parent.try_compose(child).unwrap();

        assert!(world.position.approx_eq(Vector3::Y, EPSILON));
    }

    #[test]
    fn sheared_composition() {
        let parent = Transform::from_scale(Vector3::new(2.0, 1.0, 1.0));

        let child = Transform::from_rotation(Quaternion::from_rotation_z(FRAC_PI_4));

        assert!(parent.compose(child).is_finite());
        assert!(parent.try_compose(child).is_none());
    }

    #[test]
    fn interpolation() {
        let a = Transform::IDENTITY;

        let b = Transform::new(
            Vector3::new(10.0, 0.0, 0.0),
            Quaternion::from_rotation_y(FRAC_PI_2),
            Vector3::splat(3.0),
        );

        let result = a.interpolate(b, 0.5).unwrap();

        assert!(
            result
                .position
                .approx_eq(Vector3::new(5.0, 0.0, 0.0), EPSILON,)
        );

        assert!(
            result
                .rotation
                .rotation_eq(Quaternion::from_rotation_y(FRAC_PI_4), EPSILON,)
        );

        assert_eq!(result.scale, Vector3::splat(2.0));
    }

    #[test]
    fn interpolation_endpoints() {
        let a = Transform::IDENTITY;

        let b = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_x(0.75),
            Vector3::splat(2.0),
        );

        assert!(a.interpolate(b, 0.0).unwrap().approx_eq(a, EPSILON));

        assert!(a.interpolate(b, 1.0).unwrap().approx_eq(b, EPSILON));
    }

    #[test]
    fn invalid_interpolation() {
        assert!(
            Transform::IDENTITY
                .interpolate(Transform::IDENTITY, f32::NAN,)
                .is_none()
        );
    }

    #[test]
    fn equivalent_rotations() {
        let a = Transform::from_rotation(Quaternion::from_rotation_y(0.75));

        let b = Transform::from_rotation(-a.rotation);

        assert_ne!(a, b);
        assert!(a.approx_eq(b, EPSILON));
    }

    #[test]
    fn validation() {
        assert!(Transform::IDENTITY.is_finite());
        assert!(Transform::IDENTITY.is_valid());
        assert!(Transform::IDENTITY.is_invertible());

        let invalid = Transform::from_rotation(Quaternion::ZERO);

        assert!(invalid.is_finite());
        assert!(!invalid.is_valid());
        assert!(!invalid.is_invertible());
    }

    #[test]
    fn non_finite_transform() {
        let transform = Transform::from_position(Vector3::new(f32::NAN, 0.0, 0.0));

        assert!(!transform.is_finite());
        assert!(!transform.is_valid());
    }

    #[test]
    fn matrix_conversion() {
        let transform = Transform::from_position(Vector3::ONE);

        assert_eq!(Matrix4::from(transform), transform.to_matrix(),);
    }

    #[test]
    fn reset() {
        let mut transform = Transform::new(
            Vector3::ONE,
            Quaternion::from_rotation_y(0.75),
            Vector3::splat(2.0),
        );

        transform.reset();

        assert_eq!(transform, Transform::IDENTITY);
    }
}
