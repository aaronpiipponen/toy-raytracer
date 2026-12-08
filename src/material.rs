//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    /// The colour multiplied into the ray's path and the scattered ray, or `None` when absorbed.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse surface that scatters in a random direction around the normal.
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

/// A metal surface that reflects about the normal, blurred by a fuzz factor in 0..=1.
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

/// A glass surface with a refractive index: it refracts by Snell's law and reflects by Schlick's
/// approximation.
pub struct Dielectric {
    /// The refractive index of the glass.
    pub refraction_index: f64,
}

impl Dielectric {
    pub fn new(refraction_index: f64) -> Self {
        Dielectric { refraction_index }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let attenuation = Colour::new(1.0, 1.0, 1.0);
        let ratio = if hit.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };
        let unit_direction = ray_in.direction.unit();
        let cos_theta = (-unit_direction).dot(hit.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        let cannot_refract = ratio * sin_theta > 1.0;
        let direction = if cannot_refract || reflectance(cos_theta, ratio) > rng.next_f64() {
            reflect(unit_direction, hit.normal)
        } else {
            refract(unit_direction, hit.normal, ratio)
        };
        Some((attenuation, Ray::new(hit.point, direction)))
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
}

/// The direction a ray bends to when it crosses a surface with the given index ratio.
fn refract(uv: Vec3, n: Vec3, ratio: f64) -> Vec3 {
    let cos_theta = (-uv).dot(n).min(1.0);
    let r_out_perp = (uv + n * cos_theta) * ratio;
    let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
    r_out_perp + r_out_parallel
}

/// Schlick's approximation of the fraction of light reflected at the given cosine.
fn reflectance(cosine: f64, ratio: f64) -> f64 {
    let r0 = ((1.0 - ratio) / (1.0 + ratio)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

/// A uniformly random direction on the unit sphere, by rejection sampling.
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

    fn a_hit(normal: Vec3, material: Rc<dyn Material>) -> HitRecord {
        HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal,
            material,
            front_face: true,
        }
    }

    fn an_inside_hit(normal: Vec3, material: Rc<dyn Material>) -> HitRecord {
        HitRecord {
            front_face: false,
            ..a_hit(normal, material)
        }
    }

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let material = Rc::new(Lambertian::new(albedo));
        let hit = a_hit(Vec3::new(0.0, 0.0, 1.0), material.clone());
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = material
                .scatter(&ray_in, &hit, &mut rng)
                .expect("a diffuse material always scatters");
            assert_eq!(attenuation, albedo);
            assert!(scattered.direction.dot(hit.normal) > 0.0);
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let hit = a_hit(Vec3::new(0.0, 0.0, 1.0), Rc::new(Metal::new(albedo, 0.0)));
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("the reflection leaves the surface");
        assert_eq!(attenuation, albedo);
        assert!((scattered.direction.x).abs() < 1e-9);
        assert!((scattered.direction.y).abs() < 1e-9);
        assert!((scattered.direction.z - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_metal_reflection_into_the_surface_is_absorbed() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let hit = a_hit(Vec3::new(0.0, 0.0, -1.0), Rc::new(Metal::new(albedo, 0.0)));
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        assert!(material.scatter(&ray_in, &hit, &mut rng).is_none());
    }

    #[test]
    fn a_glass_ray_beyond_the_critical_angle_is_reflected() {
        let material = Dielectric::new(1.5);
        let hit = an_inside_hit(Vec3::new(0.0, 0.0, 1.0), Rc::new(Dielectric::new(1.5)));
        let ray_in = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(3.0_f64.sqrt() / 2.0, 0.0, -0.5),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass never absorbs");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        let expected = Vec3::new(3.0_f64.sqrt() / 2.0, 0.0, 0.5);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_glass_ray_entering_at_an_angle_bends_towards_the_normal() {
        let material = Dielectric::new(1.5);
        let hit = a_hit(Vec3::new(0.0, 0.0, 1.0), Rc::new(Dielectric::new(1.5)));
        let ray_in = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0_f64.sqrt() / 2.0, 0.0, -2.0_f64.sqrt() / 2.0),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass never absorbs");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        let expected = Vec3::new(0.4714045207910317, 0.0, -0.8819171036881969);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }
}
