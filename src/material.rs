//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    /// The attenuation and the scattered ray, or nothing when the surface absorbs the ray.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse material: scatters in a random direction around the normal, attenuated by its albedo.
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

/// A metal material: reflects about the normal, blurred by a fuzz factor in 0..=1.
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

/// A glass material: refracts by its refraction index, reflects on total internal
/// reflection, and chooses between reflection and refraction by Schlick's approximation.
/// It does not attenuate.
pub struct Dielectric {
    pub refraction_index: f64,
}

impl Dielectric {
    pub fn new(refraction_index: f64) -> Self {
        Dielectric { refraction_index }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let refraction_ratio = if hit.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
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
        Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
}

fn refract(v: Vec3, n: Vec3, eta_ratio: f64) -> Vec3 {
    let cos_theta = (-v).dot(n).min(1.0);
    let r_out_perp = (v + n * cos_theta) * eta_ratio;
    let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).sqrt();
    r_out_perp + r_out_parallel
}

fn schlick(cosine: f64, refraction_ratio: f64) -> f64 {
    let mut r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
    r0 *= r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powi(3)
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

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Lambertian::new(albedo)),
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = hit
                .material
                .scatter(&ray, &hit, &mut rng)
                .expect("a diffuse material scatters");
            assert_eq!(attenuation, albedo);
            assert!(scattered.direction.dot(hit.normal) > 0.0);
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Metal::new(albedo, 0.0)),
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = hit
            .material
            .scatter(&ray, &hit, &mut rng)
            .expect("the reflection leaves the surface");
        assert_eq!(attenuation, albedo);
        let expected = Vec3::new(0.0, 0.0, 1.0);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_metal_with_fuzz_bends_the_reflection_away_from_the_mirror_direction() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Metal::new(albedo, 0.3)),
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = hit
            .material
            .scatter(&ray, &hit, &mut rng)
            .expect("the fuzzed reflection leaves the surface");
        assert_eq!(attenuation, albedo);
        assert!(
            scattered.direction.dot(hit.normal) > 0.0,
            "the fuzzed reflection leaves the surface on the normal side"
        );
        let mirror = Vec3::new(0.0, 0.0, 1.0);
        assert!(
            ((scattered.direction - mirror).length() - 0.3).abs() < 1e-9,
            "the blur is the fuzz factor times a unit vector"
        );
    }

    #[test]
    fn a_metal_reflection_into_the_surface_is_absorbed() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, -1.0),
            front_face: false,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Metal::new(albedo, 0.0)),
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        assert!(hit.material.scatter(&ray, &hit, &mut rng).is_none());
    }

    #[test]
    fn a_glass_ray_entering_at_an_angle_refracts_by_snell() {
        let theta = 30.0_f64.to_radians();
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Dielectric::new(1.5)),
        };
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(theta.sin(), 0.0, -theta.cos()),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = hit
            .material
            .scatter(&ray, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        let expected = Vec3::new(1.0 / 3.0, 0.0, -(8.0_f64 / 9.0).sqrt());
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_glass_ray_leaving_past_the_critical_angle_reflects_internally() {
        let z = (1.0 - 0.81_f64).sqrt();
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, -1.0),
            front_face: false,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Dielectric::new(1.5)),
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.9, 0.0, z));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = hit
            .material
            .scatter(&ray, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        let expected = Vec3::new(0.9, 0.0, -z);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_glass_ray_at_grazing_incidence_reflects_by_schlick() {
        let theta = 88.0_f64.to_radians();
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Dielectric::new(1.5)),
        };
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(theta.sin(), 0.0, -theta.cos()),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = hit
            .material
            .scatter(&ray, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        let expected = Vec3::new(theta.sin(), 0.0, theta.cos());
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }
}
