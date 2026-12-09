//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// An axis-aligned box given by its minimum and maximum corners.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Build a box from its minimum and maximum corners.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    /// Test whether the ray meets the box with a hit distance inside `t_min..t_max`.
    ///
    /// A direction component of zero gives an infinite inverse. `f64::max` and `f64::min` return
    /// the other operand for a `NaN` bound, so a ray whose origin lies on a face, with a zero
    /// direction on that axis, stays inside the slab and the test never rejects a ray that can
    /// hit. Rejection uses a strict `>` comparison, so a box with zero extent on one axis, such as
    /// a triangle whose vertices share one plane coordinate, accepts a ray that reaches it. On
    /// that axis `t0` equals `t1`, and `>=` would reject every ray. An empty input interval
    /// returns `false` because `t_near` cannot drop below `t_min` and `t_far` cannot rise above
    /// `t_max`.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let mut t_near = t_min;
        let mut t_far = t_max;
        let slabs = [
            (ray.origin.x, ray.direction.x, self.min.x, self.max.x),
            (ray.origin.y, ray.direction.y, self.min.y, self.max.y),
            (ray.origin.z, ray.direction.z, self.min.z, self.max.z),
        ];
        for (origin, direction, min, max) in slabs {
            let inverse = 1.0 / direction;
            let mut t0 = (min - origin) * inverse;
            let mut t1 = (max - origin) * inverse;
            if inverse < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_near = t_near.max(t0);
            t_far = t_far.min(t1);
            if t_near > t_far {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_hits_the_box() {
        let box_ = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(box_.hit(&ray, 0.001, f64::INFINITY));
    }

    #[test]
    fn a_ray_beside_the_box_misses() {
        let box_ = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(!box_.hit(
            &Ray::new(Vec3::new(2.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0)),
            0.001,
            f64::INFINITY
        ));
        assert!(!box_.hit(
            &Ray::new(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, 1.0)),
            0.001,
            f64::INFINITY
        ));
    }

    #[test]
    fn a_ray_hits_a_flat_box() {
        let box_ = Aabb::new(Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, 1.0, -2.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(box_.hit(&ray, 0.001, f64::INFINITY));
    }
}
