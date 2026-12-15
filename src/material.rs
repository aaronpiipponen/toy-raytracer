//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse surface material.
pub struct Lambertian {
    pub albedo: Colour,
}

impl Lambertian {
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

/// A metal surface material.
///
/// The fuzz factor is in 0..=1.
pub struct Metal {
    pub albedo: Colour,
    pub fuzz: f64,
}

impl Metal {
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

/// A glass surface material.
///
/// The refractive index is greater than 1.
pub struct Dielectric {
    pub ior: f64,
}

impl Dielectric {
    pub fn new(ior: f64) -> Self {
        Dielectric { ior }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let attenuation = Vec3::new(1.0, 1.0, 1.0);
        let refraction_ratio = if hit.front_face {
            1.0 / self.ior
        } else {
            self.ior
        };
        let unit_direction = ray_in.direction.unit();
        let cos_theta = (-unit_direction).dot(hit.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let direction = if cannot_refract || schlick(cos_theta, refraction_ratio) > rng.next_f64() {
            reflect(unit_direction, hit.normal)
        } else {
            refract(unit_direction, hit.normal, refraction_ratio)
        };
        Some((attenuation, Ray::new(hit.point, direction)))
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
}

fn refract(unit_direction: Vec3, normal: Vec3, refraction_ratio: f64) -> Vec3 {
    let cos_theta = (-unit_direction).dot(normal);
    let r_out_perp = (unit_direction + normal * cos_theta) * refraction_ratio;
    let r_out_parallel = normal * (-(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt());
    r_out_perp + r_out_parallel
}

fn schlick(cosine: f64, refraction_ratio: f64) -> f64 {
    let r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
    r0 * r0 + (1.0 - r0 * r0) * (1.0 - cosine).powi(5)
}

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
    use std::rc::Rc;

    use super::*;

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let material = Lambertian::new(albedo);
        let hit = HitRecord::new(
            &Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0)),
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.0,
            0.0,
            Rc::new(Lambertian::new(albedo)),
        );
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = material
                .scatter(&ray_in, &hit, &mut rng)
                .expect("a scattered ray");
            assert_eq!(attenuation, albedo);
            assert!(scattered.direction.dot(hit.normal) > 0.0);
            assert_eq!(scattered.origin, hit.point);
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let hit = HitRecord::new(
            &Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0)),
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.0,
            0.0,
            Rc::new(Metal::new(albedo, 0.0)),
        );
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a scattered ray");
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
        let hit = HitRecord::new(
            &Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, -1.0),
            0.0,
            0.0,
            Rc::new(Metal::new(albedo, 0.0)),
        );
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        assert!(material.scatter(&ray_in, &hit, &mut rng).is_none());
    }

    #[test]
    fn a_glass_ray_entering_at_an_angle_refracts_toward_the_normal() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.6, 0.0, -0.8));
        let hit = HitRecord::new(
            &ray_in,
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.0,
            0.0,
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a scattered ray");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(scattered.origin, hit.point);
        let expected = Vec3::new(0.4, 0.0, -0.916515138991168);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_glass_ray_leaving_at_an_angle_refracts_away_from_the_normal() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.6, 0.0, 0.8));
        let hit = HitRecord::new(
            &ray_in,
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.0,
            0.0,
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a scattered ray");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(scattered.origin, hit.point);
        let expected = Vec3::new(0.9, 0.0, 0.4358898943540673);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_glass_ray_inside_at_a_shallow_angle_reflects() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.9, 0.0, 0.4358898943540673),
        );
        let hit = HitRecord::new(
            &ray_in,
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            0.0,
            0.0,
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a scattered ray");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(scattered.origin, hit.point);
        let expected = Vec3::new(0.9, 0.0, -0.4358898943540673);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }
}
