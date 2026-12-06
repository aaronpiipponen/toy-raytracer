//! Anything a ray can hit, the record of where it hit, and the boxes that bound it.

use std::rc::Rc;

use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// Where a ray hit a surface: the distance along the ray, the point, the normal facing the ray,
/// the face side, the texture coordinates and the material the surface scatters with.
#[derive(Clone)]
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub front_face: bool,
    pub u: f64,
    pub v: f64,
    pub material: Rc<dyn Material>,
}

impl HitRecord {
    /// Build a record from the outward normal, flipping it to face the ray and recording the side.
    /// `u` and `v` are the texture coordinates in 0..=1.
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
        HitRecord {
            t,
            point,
            normal: if front_face {
                outward_normal
            } else {
                -outward_normal
            },
            front_face,
            u,
            v,
            material,
        }
    }
}

impl std::fmt::Debug for HitRecord {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HitRecord")
            .field("t", &self.t)
            .field("point", &self.point)
            .field("normal", &self.normal)
            .field("front_face", &self.front_face)
            .field("u", &self.u)
            .field("v", &self.v)
            .finish_non_exhaustive()
    }
}

/// An axis-aligned bounding box: the corners with the smallest and largest coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub minimum: Vec3,
    pub maximum: Vec3,
}

impl Aabb {
    /// A box with the given opposite corners.
    pub fn new(minimum: Vec3, maximum: Vec3) -> Self {
        Aabb { minimum, maximum }
    }

    /// The smallest box enclosing both boxes.
    pub fn union(self, other: Aabb) -> Aabb {
        Aabb::new(
            Vec3::new(
                self.minimum.x.min(other.minimum.x),
                self.minimum.y.min(other.minimum.y),
                self.minimum.z.min(other.minimum.z),
            ),
            Vec3::new(
                self.maximum.x.max(other.maximum.x),
                self.maximum.y.max(other.maximum.y),
                self.maximum.z.max(other.maximum.z),
            ),
        )
    }

    /// Whether the ray crosses the box with a parameter in `t_min..t_max`.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        let mut nearest = t_min;
        let mut farthest = t_max;
        let axes = [
            (
                ray.origin.x,
                ray.direction.x,
                self.minimum.x,
                self.maximum.x,
            ),
            (
                ray.origin.y,
                ray.direction.y,
                self.minimum.y,
                self.maximum.y,
            ),
            (
                ray.origin.z,
                ray.direction.z,
                self.minimum.z,
                self.maximum.z,
            ),
        ];
        for (origin, direction, minimum, maximum) in axes {
            if direction.abs() < 1e-12 {
                if origin < minimum || origin > maximum {
                    return false;
                }
            } else {
                let inverse = 1.0 / direction;
                let mut first = (minimum - origin) * inverse;
                let mut second = (maximum - origin) * inverse;
                if first > second {
                    std::mem::swap(&mut first, &mut second);
                }
                nearest = nearest.max(first);
                farthest = farthest.min(second);
                if nearest > farthest {
                    return false;
                }
            }
        }
        true
    }
}

/// A shape that a ray can hit and that reports a bounding box.
pub trait Hittable {
    /// The nearest hit with `t` in `t_min..t_max`, if any.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;

    /// The axis-aligned box that contains the object, or `None` when it has no finite bound.
    fn bounding_box(&self) -> Option<Aabb>;
}

/// A scene: every object, hit in order of distance.
#[derive(Default)]
pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    /// Add an object to the scene.
    pub fn add(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }
}

impl Hittable for HittableList {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut nearest: Option<HitRecord> = None;
        for object in &self.objects {
            let limit = nearest.as_ref().map_or(t_max, |hit| hit.t);
            if let Some(bounding) = object.bounding_box() {
                if !bounding.hit(ray, t_min, limit) {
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
        self.objects
            .iter()
            .filter_map(|object| object.bounding_box())
            .reduce(Aabb::union)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_through_a_flat_box_hits_it() {
        let flat = Aabb::new(Vec3::new(-1.0, -1.0, -3.0), Vec3::new(1.0, 1.0, -3.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(flat.hit(&ray, 0.001, f64::INFINITY));
    }

    #[test]
    fn a_ray_beside_the_box_misses_it() {
        let boxed = Aabb::new(Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, 1.0, -1.0));
        let ray = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(!boxed.hit(&ray, 0.001, f64::INFINITY));
    }

    #[test]
    fn a_union_encloses_both_boxes() {
        let first = Aabb::new(Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 1.0));
        let second = Aabb::new(Vec3::new(0.5, -1.0, -2.0), Vec3::new(2.0, 0.0, 0.0));
        let union = first.union(second);
        assert_eq!(union.minimum, Vec3::new(-1.0, -1.0, -2.0));
        assert_eq!(union.maximum, Vec3::new(2.0, 1.0, 1.0));
    }
}
