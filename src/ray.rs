//! A ray from an origin along a direction.

use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug)]
/// A half-line from an origin along a direction.
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    /// A ray from `origin` in `direction`; the direction need not be unit length.
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray { origin, direction }
    }

    /// The point `t` units along the ray from its origin.
    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }
}
