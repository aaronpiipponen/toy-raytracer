//! Infinite planes.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub u_axis: Vec3,
    pub v_axis: Vec3,
    pub material: Rc<dyn Material>,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, material: Rc<dyn Material>) -> Self {
        let axis = if normal.x.abs() <= normal.y.abs() && normal.x.abs() <= normal.z.abs() {
            Vec3::new(1.0, 0.0, 0.0)
        } else if normal.y.abs() <= normal.z.abs() {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };
        let u_axis = normal.cross(axis).unit();
        let v_axis = normal.cross(u_axis).unit();
        Plane {
            point,
            normal,
            u_axis,
            v_axis,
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
        let rel = point - self.point;
        let u = rel.dot(self.u_axis).rem_euclid(1.0);
        let v = rel.dot(self.v_axis).rem_euclid(1.0);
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
    use crate::material::Lambertian;
    use crate::vec3::Colour;

    use super::*;

    fn plane() -> Plane {
        Plane::new(
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
        )
    }

    #[test]
    fn a_ray_hitting_the_plane_front_carries_modulo_texture_coordinates() {
        let plane = plane();
        let ray = Ray::new(Vec3::new(0.25, 1.5, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).expect("the ray hits");
        assert!((hit.t - 2.0).abs() < 1e-9);
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.5).abs() < 1e-9);
        assert!((hit.v - 0.75).abs() < 1e-9);
        assert!(plane.bounding_box().is_none());
    }

    #[test]
    fn a_ray_parallel_to_the_plane_misses() {
        let plane = plane();
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(plane.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
