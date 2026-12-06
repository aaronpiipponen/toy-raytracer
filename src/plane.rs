//! Infinite planes.

use std::rc::Rc;

use crate::hittable::{Aabb, HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// An infinite plane with a surface material.
pub struct Plane {
    point: Vec3,
    normal: Vec3,
    material: Rc<dyn Material>,
}

impl Plane {
    /// An infinite plane through `point` with the given normal, which is normalized. The material
    /// covers both sides.
    pub fn new(point: Vec3, normal: Vec3, material: Rc<dyn Material>) -> Self {
        Plane {
            point,
            normal: normal.unit(),
            material,
        }
    }

    /// Two unit axes in the plane, used to map a hit point to texture coordinates.
    fn axes(&self) -> (Vec3, Vec3) {
        let helper = if self.normal.x.abs() > 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let first = self.normal.cross(helper).unit();
        (first, self.normal.cross(first))
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denominator = ray.direction.dot(self.normal);
        if denominator.abs() < 1e-12 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        let (first, second) = self.axes();
        Some(HitRecord::new(
            ray,
            t,
            point,
            self.normal,
            point.dot(first).rem_euclid(1.0),
            point.dot(second).rem_euclid(1.0),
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

    fn grey() -> Rc<dyn Material> {
        Rc::new(Lambertian::new(Vec3::new(0.5, 0.5, 0.5)))
    }

    #[test]
    fn a_ray_from_above_hits_the_plane_where_it_crosses() {
        let plane = Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), grey());
        let ray = Ray::new(Vec3::new(0.25, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).expect("the ray hits");
        assert!((hit.t - 1.0).abs() < 1e-12);
        assert_eq!(hit.point, Vec3::new(0.25, -1.0, 0.0));
        assert!(hit.front_face);
        assert!((0.0..1.0).contains(&hit.u));
        assert!((0.0..1.0).contains(&hit.v));
    }

    #[test]
    fn a_ray_parallel_to_the_plane_misses() {
        let plane = Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), grey());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(plane.hit(&ray, 0.001, f64::INFINITY).is_none());
    }

    #[test]
    fn a_plane_reports_no_bounding_box() {
        let plane = Plane::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), grey());
        assert!(plane.bounding_box().is_none());
    }
}
