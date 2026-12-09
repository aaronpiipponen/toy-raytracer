//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// An axis-aligned box from `min` to `max`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// A box spanning `min` to `max` on each axis.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    /// Whether the ray overlaps the box between `t_min` and `t_max`.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let origin = [ray.origin.x, ray.origin.y, ray.origin.z];
        let direction = [ray.direction.x, ray.direction.y, ray.direction.z];
        let min = [self.min.x, self.min.y, self.min.z];
        let max = [self.max.x, self.max.y, self.max.z];
        let mut closest = t_min;
        let mut farthest = t_max;
        for axis in 0..3 {
            let inverse = 1.0 / direction[axis];
            let mut near = (min[axis] - origin[axis]) * inverse;
            let mut far = (max[axis] - origin[axis]) * inverse;
            if near > far {
                std::mem::swap(&mut near, &mut far);
            }
            closest = closest.max(near);
            farthest = farthest.min(far);
            if closest > farthest {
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
    fn the_box_test_accepts_a_crossing_ray_and_rejects_a_missing_ray() {
        let box_ = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        let crossing = Ray::new(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(box_.hit(&crossing, 0.001, f64::INFINITY));
        let missing = Ray::new(Vec3::new(2.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!box_.hit(&missing, 0.001, f64::INFINITY));
    }
}
