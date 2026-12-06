//! Infinite planes.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// An infinite plane through `point` with a unit normal and its material.
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Rc<dyn Material>,
}

impl Plane {
    /// An infinite plane through `point` with the direction of `normal`, stored normalized, and
    /// the given material.
    pub fn new(point: Vec3, normal: Vec3, material: Rc<dyn Material>) -> Self {
        Plane {
            point,
            normal: normal.unit(),
            material,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denominator = self.normal.dot(ray.direction);
        if denominator == 0.0 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        // A helper axis that differs from the normal keeps the in-plane axes nonzero.
        let helper = if self.normal.x.abs() > 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u_axis = self.normal.cross(helper).unit();
        let v_axis = self.normal.cross(u_axis);
        let offset = point - self.point;
        let u = offset.dot(u_axis).rem_euclid(1.0);
        let v = offset.dot(v_axis).rem_euclid(1.0);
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

    fn bounding_box(&self) -> Option<Aabb> {
        None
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
    fn a_ray_hits_the_plane_with_texture_coordinates_modulo_one() {
        let plane = Plane::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), gray());
        let ray = Ray::new(Vec3::new(0.25, 0.5, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = plane
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the ray hits the plane");
        assert!((hit.t - 1.0).abs() < 1e-9);
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.5).abs() < 1e-9);
        assert!((hit.v - 0.75).abs() < 1e-9);
    }
}
