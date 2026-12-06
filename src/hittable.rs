//! Anything a ray can hit, and the record of where it hit.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// Where a ray hit a surface: the distance along the ray, the point, the normal against the ray,
/// the face side, the texture coordinates and the material of the object.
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
    /// A hit record whose normal faces against the ray, with the face side, texture coordinates
    /// and material recorded.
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
    /// The nearest hit with `t` greater than `t_min` and less than `t_max`, if any.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;

    /// The axis-aligned box that contains the whole object, or `None` when the object has no
    /// finite box or cannot guarantee one.
    fn bounding_box(&self) -> Option<Aabb>;
}

/// A scene of objects, tested in insertion order, that returns the nearest hit.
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
            if object
                .bounding_box()
                .is_some_and(|bounds| !bounds.intersects(ray, t_min, limit))
            {
                continue;
            }
            if let Some(hit) = object.hit(ray, t_min, limit) {
                nearest = Some(hit);
            }
        }
        nearest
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

    // Always reports a hit, so a list that returns `None` must have skipped it by its box.
    struct ObjectWithMissedBox;

    impl Hittable for ObjectWithMissedBox {
        fn hit(&self, ray: &Ray, _t_min: f64, _t_max: f64) -> Option<HitRecord> {
            Some(HitRecord::new(
                ray,
                0.5,
                ray.at(0.5),
                Vec3::new(0.0, 0.0, 1.0),
                0.0,
                0.0,
                Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
            ))
        }

        fn bounding_box(&self) -> Option<Aabb> {
            Some(Aabb::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 1.0, 1.0),
            ))
        }
    }

    #[test]
    fn the_list_skips_an_object_whose_box_the_ray_misses() {
        let mut world = HittableList::default();
        world.add(Box::new(ObjectWithMissedBox));
        let ray = Ray::new(Vec3::new(5.0, 5.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(world.hit(&ray, 0.001, f64::INFINITY).is_none());
    }
}
