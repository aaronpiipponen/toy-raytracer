//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// An axis-aligned box that spans `min` to `max` on each axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// A box that spans `min` to `max` on each axis.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    /// Whether the ray crosses the box with `t` in `t_min..t_max`.
    pub fn intersects(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let origins = [ray.origin.x, ray.origin.y, ray.origin.z];
        let directions = [ray.direction.x, ray.direction.y, ray.direction.z];
        let mins = [self.min.x, self.min.y, self.min.z];
        let maxs = [self.max.x, self.max.y, self.max.z];
        let mut near = t_min;
        let mut far = t_max;
        for axis in 0..3 {
            // A ray parallel to this slab crosses it only when its origin lies inside the slab.
            if directions[axis] == 0.0 {
                if origins[axis] < mins[axis] || origins[axis] > maxs[axis] {
                    return false;
                }
                continue;
            }
            let inverse = 1.0 / directions[axis];
            let mut first = (mins[axis] - origins[axis]) * inverse;
            let mut second = (maxs[axis] - origins[axis]) * inverse;
            if first > second {
                std::mem::swap(&mut first, &mut second);
            }
            near = near.max(first);
            far = far.min(second);
            // Touching counts as a crossing: a flat box has the same `t` at both faces on one
            // axis, and a triangle lies in such a box.
            if near > far {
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
    fn a_ray_intersects_a_box_only_across_its_slabs() {
        let bounds = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        let through = Ray::new(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(bounds.intersects(&through, 0.001, f64::INFINITY));
        let beside = Ray::new(Vec3::new(2.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!bounds.intersects(&beside, 0.001, f64::INFINITY));
        let parallel_inside = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        assert!(bounds.intersects(&parallel_inside, 0.001, f64::INFINITY));
    }
}
