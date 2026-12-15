//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub minimum: Vec3,
    pub maximum: Vec3,
}

impl Aabb {
    pub fn new(minimum: Vec3, maximum: Vec3) -> Self {
        Aabb { minimum, maximum }
    }

    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let mut t_min = t_min;
        let mut t_max = t_max;
        for (origin, direction, minimum, maximum) in [
            (
                ray.origin.x,
                ray.direction.x,
                self.minimum.x,
                self.maximum.x,
            ),
            (
                ray.origin.y,
                ray.direction.y,
                self.minimum.y,
                self.maximum.y,
            ),
            (
                ray.origin.z,
                ray.direction.z,
                self.minimum.z,
                self.maximum.z,
            ),
        ] {
            if direction == 0.0 {
                if origin < minimum || origin > maximum {
                    return false;
                }
                continue;
            }
            let inv_direction = 1.0 / direction;
            let mut t0 = (minimum - origin) * inv_direction;
            let mut t1 = (maximum - origin) * inv_direction;
            if inv_direction < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_max < t_min {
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
    fn a_ray_through_the_box_hits_and_a_ray_beside_it_misses() {
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -3.0), Vec3::new(1.0, 1.0, -1.0));
        let through = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(aabb.hit(&through, 0.001, f64::INFINITY));
        let beside = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!aabb.hit(&beside, 0.001, f64::INFINITY));
    }
}
