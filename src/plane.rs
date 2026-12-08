//! Infinite planes.

use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::Vec3;

/// An infinite plane through `point`, with a unit outward `normal`.
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
}

impl Plane {
    /// Create a plane through `point` with `normal` scaled to unit length.
    pub fn new(point: Vec3, normal: Vec3) -> Self {
        Plane {
            point,
            normal: normal.unit(),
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
        let offset = point - self.point;
        let (u_axis, v_axis) = in_plane_axes(self.normal);
        let u = offset.dot(u_axis).rem_euclid(1.0);
        let v = offset.dot(v_axis).rem_euclid(1.0);
        Some(HitRecord::new(ray, t, point, self.normal, u, v))
    }
}

/// Two unit vectors perpendicular to `normal` and to each other.
fn in_plane_axes(normal: Vec3) -> (Vec3, Vec3) {
    let helper = if normal.x.abs() > 0.9 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let u_axis = normal.cross(helper).unit();
    let v_axis = normal.cross(u_axis);
    (u_axis, v_axis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_meets_the_plane_and_reports_in_plane_texture_coordinates() {
        let plane = Plane::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0));
        let ray = Ray::new(Vec3::new(0.25, -0.5, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).expect("the ray hits");
        assert!((hit.t - 2.0).abs() < 1e-9);
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.5).abs() < 1e-9);
        assert!((hit.v - 0.75).abs() < 1e-9);
    }
}
