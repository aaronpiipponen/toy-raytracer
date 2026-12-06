//! Spheres.

use std::f64::consts::PI;
use std::rc::Rc;

use crate::hittable::{Aabb, HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// A sphere with a surface material.
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    material: Rc<dyn Material>,
}

impl Sphere {
    /// A sphere with the given centre, radius and surface material.
    pub fn new(center: Vec3, radius: f64, material: Rc<dyn Material>) -> Self {
        Sphere {
            center,
            radius,
            material,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(ray.direction);
        let half_b = oc.dot(ray.direction);
        let c = oc.dot(oc) - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        let mut t = (-half_b - root) / a;
        if t <= t_min || t >= t_max {
            t = (-half_b + root) / a;
            if t <= t_min || t >= t_max {
                return None;
            }
        }
        let point = ray.at(t);
        let outward_normal = (point - self.center) / self.radius;
        let theta = (-outward_normal.y).acos();
        let phi = (-outward_normal.z).atan2(outward_normal.x) + PI;
        Some(HitRecord::new(
            ray,
            t,
            point,
            outward_normal,
            phi / (2.0 * PI),
            theta / PI,
            Rc::clone(&self.material),
        ))
    }

    fn bounding_box(&self) -> Option<Aabb> {
        let extent = Vec3::new(self.radius, self.radius, self.radius);
        Some(Aabb::new(self.center - extent, self.center + extent))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Lambertian;

    fn grey() -> Rc<dyn Material> {
        Rc::new(Lambertian::new(Vec3::new(0.5, 0.5, 0.5)))
    }

    #[test]
    fn a_ray_through_the_center_hits_the_near_surface() {
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5, grey());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = sphere
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the ray hits");
        assert!((hit.t - 1.5).abs() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!(hit.front_face);
    }

    #[test]
    fn a_ray_beside_the_sphere_misses() {
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5, grey());
        let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(sphere.hit(&ray, 0.001, f64::INFINITY).is_none());
    }

    #[test]
    fn a_ray_from_inside_the_sphere_hits_the_back_face() {
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, 0.0), 1.0, grey());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let hit = sphere
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the ray hits the inside");
        assert!(!hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn the_top_of_the_sphere_has_the_far_latitude() {
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, -1.0), 1.0, grey());
        let ray = Ray::new(Vec3::new(0.0, 5.0, -1.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = sphere
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the ray hits the top");
        assert!((hit.v - 1.0).abs() < 1e-12, "the top has v = 1");
        assert!((0.0..=1.0).contains(&hit.u));
    }
}
