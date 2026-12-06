//! Infinite planes.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// An infinite plane through a point, with a unit normal.
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Rc<dyn Material>,
}

impl Plane {
    /// Return a plane through `point` with `normal` normalised.
    pub fn new(point: Vec3, normal: Vec3, material: Rc<dyn Material>) -> Self {
        Plane {
            point,
            normal: normal.unit(),
            material,
        }
    }

    /// Return the axis that `u` is measured along: the world y axis crossed with the normal, or
    /// the world x axis when the normal is close to the y axis.
    fn u_axis(&self) -> Vec3 {
        let helper = if self.normal.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        helper.cross(self.normal).unit()
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denominator = ray.direction.dot(self.normal);
        if denominator.abs() < 1e-9 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        let u_axis = self.u_axis();
        let v_axis = self.normal.cross(u_axis);
        let u = point.dot(u_axis).rem_euclid(1.0);
        let v = point.dot(v_axis).rem_euclid(1.0);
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

    #[test]
    fn a_ray_through_the_plane_hits_with_modulo_texture_coordinates() {
        let plane = Plane::new(
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
        );
        let ray = Ray::new(Vec3::new(-0.25, 0.75, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = plane
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the ray hits the plane");
        assert!((hit.t - 1.0).abs() < 1e-9);
        assert_eq!(hit.point, Vec3::new(-0.25, 0.75, -1.0));
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.75).abs() < 1e-9, "u is {u}", u = hit.u);
        assert!((hit.v - 0.75).abs() < 1e-9, "v is {v}", v = hit.v);
    }
}
