//! Infinite planes.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// A point on a plane, the plane's unit normal and its material.
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Rc<dyn Material>,
}

impl Plane {
    /// A plane through `point` with `normal` stored as a unit vector.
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
        if denominator.abs() < 1e-8 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        let helper = if self.normal.x.abs() > 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u_axis = self.normal.cross(helper).unit();
        let v_axis = self.normal.cross(u_axis).unit();
        let u = point.dot(u_axis).rem_euclid(1.0);
        let v = point.dot(v_axis).rem_euclid(1.0);
        Some(HitRecord::new(
            ray,
            t,
            point,
            self.normal,
            Rc::clone(&self.material),
            u,
            v,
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

    fn grey_plane() -> Plane {
        Plane::new(
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
        )
    }

    #[test]
    fn a_ray_hits_the_plane_from_the_front() {
        let plane = grey_plane();
        let ray = Ray::new(Vec3::new(1.3, 2.25, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).expect("the ray hits");
        assert!((hit.t - 1.0).abs() < 1e-9);
        assert!((hit.point - Vec3::new(1.3, 2.25, -1.0)).length() < 1e-9);
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.25).abs() < 1e-9);
        assert!((hit.v - 0.7).abs() < 1e-9);
    }

    #[test]
    fn a_ray_parallel_to_the_plane_misses() {
        let plane = grey_plane();
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(plane.hit(&ray, 0.001, f64::INFINITY).is_none());
        assert!(plane.bounding_box().is_none());
    }
}
