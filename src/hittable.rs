//! Anything a ray can hit, and the record of where it hit.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// Where a ray hit a surface: the distance along the ray, the point, a normal facing against
/// the ray, the face side, texture coordinates (u, v), and the material of the object.
#[derive(Clone)]
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub front_face: bool,
    #[allow(dead_code)]
    pub u: f64,
    #[allow(dead_code)]
    pub v: f64,
    pub material: Rc<dyn Material>,
}

impl HitRecord {
    /// A hit record whose normal faces against the ray, with the face side recorded.
    pub fn new(
        ray: &Ray,
        t: f64,
        point: Vec3,
        outward_normal: Vec3,
        u: f64,
        v: f64,
        material: Rc<dyn Material>,
    ) -> Self {
        let front_face = ray.direction.dot(outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };
        HitRecord {
            t,
            point,
            normal,
            front_face,
            u,
            v,
            material,
        }
    }
}

pub trait Hittable {
    /// The nearest hit with `t` in `t_min..t_max`, if any.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
    /// The axis-aligned bounding box, or `None` for a shape with no box (an infinite plane).
    fn bounding_box(&self) -> Option<Aabb>;
}

/// A scene: every object, hit in order of distance.
#[derive(Default)]
pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    pub fn add(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }
}

impl Hittable for HittableList {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut nearest: Option<HitRecord> = None;
        for object in &self.objects {
            let limit = nearest.as_ref().map_or(t_max, |hit| hit.t);
            if let Some(bounding_box) = object.bounding_box() {
                if !bounding_box.hit(ray, t_min, limit) {
                    continue;
                }
            }
            if let Some(hit) = object.hit(ray, t_min, limit) {
                nearest = Some(hit);
            }
        }
        nearest
    }

    fn bounding_box(&self) -> Option<Aabb> {
        let mut result: Option<Aabb> = None;
        for object in &self.objects {
            let object_box = object.bounding_box()?;
            result = Some(match result {
                None => object_box,
                Some(found) => Aabb::new(
                    Vec3::new(
                        found.minimum.x.min(object_box.minimum.x),
                        found.minimum.y.min(object_box.minimum.y),
                        found.minimum.z.min(object_box.minimum.z),
                    ),
                    Vec3::new(
                        found.maximum.x.max(object_box.maximum.x),
                        found.maximum.y.max(object_box.maximum.y),
                        found.maximum.z.max(object_box.maximum.z),
                    ),
                ),
            });
        }
        result
    }
}
