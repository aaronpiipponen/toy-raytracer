//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// A box from `min` to `max` along each axis.
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Build a box from its opposite corners.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    /// Whether the ray meets the box for some `t` in `t_min..t_max`.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let mut closest = t_min;
        let mut farthest = t_max;
        for (origin, direction, min, max) in [
            (ray.origin.x, ray.direction.x, self.min.x, self.max.x),
            (ray.origin.y, ray.direction.y, self.min.y, self.max.y),
            (ray.origin.z, ray.direction.z, self.min.z, self.max.z),
        ] {
            if direction == 0.0 {
                if origin < min || origin > max {
                    return false;
                }
            } else {
                let inverse = 1.0 / direction;
                let mut near = (min - origin) * inverse;
                let mut far = (max - origin) * inverse;
                if near > far {
                    std::mem::swap(&mut near, &mut far);
                }
                closest = closest.max(near);
                farthest = farthest.min(far);
                if closest > farthest {
                    return false;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_hits_the_box_between_its_slabs_and_misses_beside_it() {
        let bounds = Aabb::new(Vec3::new(-0.5, -0.5, -1.5), Vec3::new(0.5, 0.5, -0.5));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(bounds.hit(&ray, 0.001, f64::INFINITY));
        let beside = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!bounds.hit(&beside, 0.001, f64::INFINITY));
        let behind = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        assert!(!bounds.hit(&behind, 0.001, f64::INFINITY));
    }
}
