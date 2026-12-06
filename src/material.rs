//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    /// Return the attenuation and the scattered ray, or nothing when the ray is absorbed.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse material that scatters in a random direction around the surface normal.
pub struct Lambertian {
    pub albedo: Colour,
}

impl Lambertian {
    /// A diffuse material with the given albedo.
    pub fn new(albedo: Colour) -> Self {
        Lambertian { albedo }
    }
}

impl Material for Lambertian {
    fn scatter(&self, _ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let direction = hit.normal + random_unit_vector(rng);
        Some((self.albedo, Ray::new(hit.point, direction)))
    }
}

/// A metal material that reflects about the normal, blurred by its fuzz factor.
pub struct Metal {
    pub albedo: Colour,
    /// The blur factor, in 0..=1.
    pub fuzz: f64,
}

impl Metal {
    /// A metal material with the given albedo and fuzz factor in 0..=1.
    pub fn new(albedo: Colour, fuzz: f64) -> Self {
        Metal { albedo, fuzz }
    }
}

impl Material for Metal {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let reflected = reflect(ray_in.direction.unit(), hit.normal);
        let scattered = reflected + random_unit_vector(rng) * self.fuzz;
        if scattered.dot(hit.normal) <= 0.0 {
            None
        } else {
            Some((self.albedo, Ray::new(hit.point, scattered)))
        }
    }
}

/// The direction an incoming direction reflects to about a normal.
fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
}

/// A uniformly distributed unit vector, by rejection sampling in the unit ball.
fn random_unit_vector(rng: &mut Rng) -> Vec3 {
    loop {
        let p = Vec3::new(
            2.0 * rng.next_f64() - 1.0,
            2.0 * rng.next_f64() - 1.0,
            2.0 * rng.next_f64() - 1.0,
        );
        let len_squared = p.dot(p);
        if len_squared > 1e-12 && len_squared <= 1.0 {
            return p.unit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    fn hit_with(normal: Vec3, material: Rc<dyn Material>) -> HitRecord {
        HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal,
            material,
        }
    }

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let material = Lambertian::new(albedo);
        let normal = Vec3::new(0.0, 0.0, 1.0);
        let hit = hit_with(normal, Rc::new(Lambertian::new(albedo)));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = material
                .scatter(&ray, &hit, &mut rng)
                .expect("diffuse scatters");
            assert_eq!(attenuation, albedo);
            assert!(
                scattered.direction.dot(normal) > 0.0,
                "the scattered direction leaves the surface"
            );
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let normal = Vec3::new(0.0, 0.0, 1.0);
        let hit = hit_with(normal, Rc::new(Metal::new(albedo, 0.0)));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("metal scatters");
        assert_eq!(attenuation, albedo);
        let expected = Vec3::new(0.0, 0.0, 1.0);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_metal_reflection_into_the_surface_is_absorbed() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let normal = Vec3::new(0.0, 0.0, -1.0);
        let hit = hit_with(normal, Rc::new(Metal::new(albedo, 0.0)));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        assert!(material.scatter(&ray, &hit, &mut rng).is_none());
    }
}
