//! Axis-aligned bounding boxes.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// An axis-aligned bounding box between a minimum corner and a maximum corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Build a box from its minimum and maximum corners.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    /// Return the smallest axis-aligned box that contains both boxes.
    pub fn surrounding(a: Aabb, b: Aabb) -> Self {
        Aabb::new(
            Vec3::new(
                a.min.x.min(b.min.x),
                a.min.y.min(b.min.y),
                a.min.z.min(b.min.z),
            ),
            Vec3::new(
                a.max.x.max(b.max.x),
                a.max.y.max(b.max.y),
                a.max.z.max(b.max.z),
            ),
        )
    }

    /// Return true when the ray passes through the box with `t` in `t_min..t_max`.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let origin = [ray.origin.x, ray.origin.y, ray.origin.z];
        let direction = [ray.direction.x, ray.direction.y, ray.direction.z];
        let min = [self.min.x, self.min.y, self.min.z];
        let max = [self.max.x, self.max.y, self.max.z];
        let mut t_min = t_min;
        let mut t_max = t_max;
        for axis in 0..3 {
            if direction[axis] == 0.0 {
                if origin[axis] < min[axis] || origin[axis] > max[axis] {
                    return false;
                }
                continue;
            }
            let inv = 1.0 / direction[axis];
            let mut t0 = (min[axis] - origin[axis]) * inv;
            let mut t1 = (max[axis] - origin[axis]) * inv;
            if inv < 0.0 {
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
    use std::rc::Rc;

    use crate::hittable::Hittable;
    use crate::material::Lambertian;
    use crate::plane::Plane;
    use crate::sphere::Sphere;
    use crate::triangle::Triangle;
    use crate::vec3::Colour;

    #[test]
    fn a_ray_through_the_box_hits_and_a_ray_beside_it_misses() {
        let aabb = Aabb::new(Vec3::new(-0.5, -0.5, -2.5), Vec3::new(0.5, 0.5, -1.5));
        let through = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(aabb.hit(&through, 0.001, f64::INFINITY));
        let beside = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!aabb.hit(&beside, 0.001, f64::INFINITY));
        let flat = Aabb::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(1.0, 1.0, -2.0));
        let flat_ray = Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(flat.hit(&flat_ray, 0.001, f64::INFINITY));
    }

    #[test]
    fn each_shape_reports_its_bounding_box_and_the_plane_reports_none() {
        let sphere_box = Sphere::new(
            Vec3::new(1.0, 2.0, -2.0),
            0.5,
            Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
        )
        .bounding_box();
        assert_eq!(
            sphere_box,
            Some(Aabb::new(
                Vec3::new(0.5, 1.5, -2.5),
                Vec3::new(1.5, 2.5, -1.5)
            ))
        );
        let triangle_box = Triangle::new(
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(1.0, 0.0, -2.0),
            Vec3::new(0.0, 1.0, -2.0),
            Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
        )
        .bounding_box();
        assert_eq!(
            triangle_box,
            Some(Aabb::new(
                Vec3::new(0.0, 0.0, -2.0),
                Vec3::new(1.0, 1.0, -2.0)
            ))
        );
        let plane_box = Plane::new(
            Vec3::new(0.0, 0.0, -3.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
        )
        .bounding_box();
        assert_eq!(plane_box, None);
    }
}
