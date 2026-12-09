//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// A box between two opposite corners, one with the smallest coordinates and one with the largest.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Build a box from its two opposite corners, with `min` no greater than `max` on every axis.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    /// Whether the ray crosses the box with a `t` in `t_min..=t_max`.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let mut t_near = t_min;
        let mut t_far = t_max;
        for (min, max, origin, direction) in [
            (self.min.x, self.max.x, ray.origin.x, ray.direction.x),
            (self.min.y, self.max.y, ray.origin.y, ray.direction.y),
            (self.min.z, self.max.z, ray.origin.z, ray.direction.z),
        ] {
            if direction == 0.0 {
                if origin < min || origin > max {
                    return false;
                }
                continue;
            }
            let inverse = 1.0 / direction;
            let first = (min - origin) * inverse;
            let second = (max - origin) * inverse;
            t_near = t_near.max(first.min(second));
            t_far = t_far.min(first.max(second));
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
    fn a_ray_through_the_box_hits() {
        let bounds = Aabb::new(Vec3::new(-0.5, -0.5, -1.5), Vec3::new(0.5, 0.5, -0.5));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(bounds.hit(&ray, 0.001, f64::INFINITY));
    }

    #[test]
    fn a_ray_beside_the_box_misses() {
        let bounds = Aabb::new(Vec3::new(-0.5, -0.5, -1.5), Vec3::new(0.5, 0.5, -0.5));
        let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!bounds.hit(&ray, 0.001, f64::INFINITY));
    }
}
