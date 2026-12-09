//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    /// Return the attenuation and scattered ray for a hit, or nothing when the ray is absorbed.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse material that scatters around the surface normal.
pub struct Lambertian {
    pub albedo: Colour,
}

impl Lambertian {
    /// Create a diffuse material with the given albedo.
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

/// A metal material that reflects about the normal, blurred by its fuzz factor in 0..=1.
pub struct Metal {
    pub albedo: Colour,
    pub fuzz: f64,
}

impl Metal {
    /// Create a metal material with the given albedo and fuzz factor in 0..=1.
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

/// A glass material that refracts by its refractive index.
pub struct Dielectric {
    pub refractive_index: f64,
}

impl Dielectric {
    /// Create a glass material with the given refractive index, above 1.
    pub fn new(refractive_index: f64) -> Self {
        Dielectric { refractive_index }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let entering = hit.front_face;
        let normal = hit.normal;
        let eta_ratio = if entering {
            1.0 / self.refractive_index
        } else {
            self.refractive_index
        };
        let unit_direction = ray_in.direction.unit();
        let cos_theta = (-unit_direction).dot(normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        let cannot_refract = eta_ratio * sin_theta > 1.0;
        let reflectance = schlick(cos_theta, eta_ratio);
        let direction = if cannot_refract || reflectance > rng.next_f64() {
            reflect(unit_direction, normal)
        } else {
            refract(unit_direction, normal, eta_ratio)
        };
        Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
}

fn refract(uv: Vec3, n: Vec3, eta_ratio: f64) -> Vec3 {
    let cos_theta = (-uv).dot(n).min(1.0);
    let r_out_perp = (uv + n * cos_theta) * eta_ratio;
    let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
    r_out_perp + r_out_parallel
}

fn schlick(cosine: f64, eta_ratio: f64) -> f64 {
    let r0 = (1.0 - eta_ratio) / (1.0 + eta_ratio);
    let r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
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
    use super::*;
    use std::rc::Rc;

    /// A hit at the given point whose outward normal faces the incoming ray.
    fn hit_at(
        ray_in: &Ray,
        point: Vec3,
        outward_normal: Vec3,
        material: Rc<dyn Material>,
    ) -> HitRecord {
        HitRecord::new(ray_in, 1.0, point, outward_normal, 0.0, 0.0, material)
    }

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let material = Lambertian::new(albedo);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = hit_at(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(albedo)),
        );
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = material
                .scatter(&ray_in, &hit, &mut rng)
                .expect("a diffuse material scatters");
            assert_eq!(attenuation, albedo);
            assert!(scattered.direction.dot(hit.normal) > 0.0);
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = hit_at(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Metal::new(albedo, 0.0)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("the reflection leaves the surface");
        assert_eq!(attenuation, albedo);
        assert!((scattered.direction.x - 0.0).abs() < 1e-9);
        assert!((scattered.direction.y - 0.0).abs() < 1e-9);
        assert!((scattered.direction.z - 1.0).abs() < 1e-9);
    }

    #[test]
    fn glass_refracts_an_entering_ray_toward_the_normal() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.5, 0.0, -1.0));
        let hit = hit_at(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert!((scattered.direction.x - 0.2981423969999719).abs() < 1e-9);
        assert!((scattered.direction.y - 0.0).abs() < 1e-9);
        assert!((scattered.direction.z + 0.9545214042184236).abs() < 1e-9);
    }

    #[test]
    fn glass_reflects_a_leaving_ray_past_the_critical_angle() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 1.0));
        let hit = hit_at(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Dielectric::new(1.5)),
        );
        assert!(!hit.front_face, "the ray leaves the glass");
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert!((scattered.direction.x - 0.7071067811865475).abs() < 1e-9);
        assert!((scattered.direction.y - 0.0).abs() < 1e-9);
        assert!((scattered.direction.z + 0.7071067811865475).abs() < 1e-9);
    }

    #[test]
    fn glass_reflects_a_grazing_entering_ray_by_schlick() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -0.001));
        let hit = hit_at(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Dielectric::new(1.5)),
        );
        assert!(hit.front_face, "the ray enters the glass");
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert!(scattered.direction.z > 0.0);
    }

    #[test]
    fn a_fuzzy_metal_reflection_into_the_surface_is_absorbed() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 1.0);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -0.01));
        let hit = hit_at(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Metal::new(albedo, 1.0)),
        );
        let mut rng = Rng::new(7);
        let absorbed = (0..100)
            .map(|_| material.scatter(&ray_in, &hit, &mut rng))
            .any(|scattered| scattered.is_none());
        assert!(absorbed, "a blur that points into the surface is absorbed");
    }
}
