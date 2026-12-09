//! Triangles.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// A determinant magnitude below this means the ray lies in the triangle's plane.
const PARALLEL_EPSILON: f64 = 1e-9;

/// A triangle with vertices `a`, `b` and `c`, wound counter-clockwise seen from outside.
pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub material: Rc<dyn Material>,
}

impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3, material: Rc<dyn Material>) -> Self {
        Triangle { a, b, c, material }
    }
}

impl Hittable for Triangle {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let edge_ab = self.b - self.a;
        let edge_ac = self.c - self.a;
        let h = ray.direction.cross(edge_ac);
        let determinant = edge_ab.dot(h);
        if determinant.abs() < PARALLEL_EPSILON {
            return None;
        }
        let inverse = 1.0 / determinant;
        let origin_to_a = ray.origin - self.a;
        let u = origin_to_a.dot(h) * inverse;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = origin_to_a.cross(edge_ab);
        let v = ray.direction.dot(q) * inverse;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let t = edge_ac.dot(q) * inverse;
        if t <= t_min || t >= t_max {
            return None;
        }
        let point = ray.at(t);
        let outward_normal = edge_ab.cross(edge_ac).unit();
        Some(HitRecord::new(
            ray,
            t,
            point,
            outward_normal,
            u,
            v,
            Rc::clone(&self.material),
        ))
    }

    fn bounding_box(&self) -> Option<Aabb> {
        let min = Vec3::new(
            self.a.x.min(self.b.x).min(self.c.x),
            self.a.y.min(self.b.y).min(self.c.y),
            self.a.z.min(self.b.z).min(self.c.z),
        );
        let max = Vec3::new(
            self.a.x.max(self.b.x).max(self.c.x),
            self.a.y.max(self.b.y).max(self.c.y),
            self.a.z.max(self.b.z).max(self.c.z),
        );
        Some(Aabb::new(min, max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Lambertian;
    use crate::vec3::Colour;

    fn diffuse_triangle(a: Vec3, b: Vec3, c: Vec3) -> Triangle {
        Triangle::new(
            a,
            b,
            c,
            Rc::new(Lambertian::new(Colour::new(0.2, 0.4, 0.8))),
        )
    }

    #[test]
    fn a_ray_hits_the_triangle_inside_its_edges() {
        let triangle = diffuse_triangle(
            Vec3::new(-0.5, -0.5, -1.0),
            Vec3::new(0.5, -0.5, -1.0),
            Vec3::new(0.0, 0.5, -1.0),
        );
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = triangle
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the ray hits");
        assert!((hit.t - 1.0).abs() < 1e-9);
        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!((hit.u - 0.25).abs() < 1e-9);
        assert!((hit.v - 0.5).abs() < 1e-9);

        let beside = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(triangle.hit(&beside, 0.001, f64::INFINITY).is_none());
    }
}
