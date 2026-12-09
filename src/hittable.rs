//! Anything a ray can hit, and the record of where it hit.

use std::rc::Rc;

use crate::aabb::Aabb;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// Where a ray hit a surface: the distance along the ray, the point, the normal facing against the
/// ray, the face side, the texture coordinates and the material of the object that was hit.
pub struct HitRecord {
    pub t: f64,
    // The origin of the bounce rays.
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
    /// A hit record whose normal faces against the ray, carrying the face side, the texture
    /// coordinates and the material that was hit.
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

    /// The axis-aligned box containing the whole object, or `None` when it has no finite box.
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
            if let Some(bounds) = object.bounding_box() {
                if !bounds.hit(ray, t_min, limit) {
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
        None
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;
    use crate::material::Lambertian;
    use crate::plane::Plane;

    struct MissedBox {
        hit_calls: Rc<Cell<u32>>,
    }

    impl Hittable for MissedBox {
        fn hit(&self, _ray: &Ray, _t_min: f64, _t_max: f64) -> Option<HitRecord> {
            self.hit_calls.set(self.hit_calls.get() + 1);
            None
        }

        fn bounding_box(&self) -> Option<Aabb> {
            Some(Aabb::new(
                Vec3::new(10.0, 10.0, 10.0),
                Vec3::new(11.0, 11.0, 11.0),
            ))
        }
    }

    #[test]
    fn the_list_skips_an_object_whose_box_the_ray_misses() {
        let hit_calls = Rc::new(Cell::new(0));
        let mut world = HittableList::default();
        world.add(Box::new(MissedBox {
            hit_calls: Rc::clone(&hit_calls),
        }));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(world.hit(&ray, 0.001, f64::INFINITY).is_none());
        assert_eq!(hit_calls.get(), 0);
    }

    #[test]
    fn the_list_tests_an_object_without_a_box() {
        let plane = Plane::new(
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(Vec3::new(0.8, 0.8, 0.8))),
        );
        assert!(plane.bounding_box().is_none());
        let mut world = HittableList::default();
        world.add(Box::new(plane));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = world.hit(&ray, 0.001, f64::INFINITY).expect("the ray hits");
        assert!((hit.t - 1.0).abs() < 1e-9);
    }
}
