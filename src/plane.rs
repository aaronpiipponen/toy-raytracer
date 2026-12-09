//! Infinite planes.

use std::rc::Rc;

use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// An infinite plane through a point, with a unit normal.
pub struct Plane {
    /// A point on the plane.
    pub point: Vec3,
    /// The unit normal of the plane.
    pub normal: Vec3,
    pub material: Rc<dyn Material>,
}

impl Plane {
    /// Build a plane through a point with a unit normal and a material.
    pub fn new(point: Vec3, normal: Vec3, material: Rc<dyn Material>) -> Self {
        Plane {
            point,
            normal,
            material,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denominator = ray.direction.dot(self.normal);
        if denominator == 0.0 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        let reference = if self.normal.x.abs() <= self.normal.y.abs()
            && self.normal.x.abs() <= self.normal.z.abs()
        {
            Vec3::new(1.0, 0.0, 0.0)
        } else if self.normal.y.abs() <= self.normal.z.abs() {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };
        let tangent = (reference - self.normal * reference.dot(self.normal)).unit();
        let bitangent = self.normal.cross(tangent).unit();
        let offset = point - self.point;
        let u = offset.dot(tangent).rem_euclid(1.0);
        let v = offset.dot(bitangent).rem_euclid(1.0);
        Some(HitRecord::new(
            ray,
            t,
            point,
            self.normal,
            u,
            v,
            Rc::clone(&self.material),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Lambertian;
    use crate::vec3::Colour;

    fn gray() -> Rc<dyn Material> {
        Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8)))
    }

    #[test]
    fn a_ray_hits_the_plane_with_texture_coordinates() {
        let plane = Plane::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), gray());
        let ray = Ray::new(Vec3::new(0.25, 0.5, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).expect("the ray hits");
        assert!((hit.t - 1.0).abs() < 1e-9);
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.25).abs() < 1e-9);
        assert!((hit.v - 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_ray_parallel_to_the_plane_misses() {
        let plane = Plane::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), gray());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(plane.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
