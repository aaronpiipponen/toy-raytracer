//! How a ray scatters where it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// How a hit ray is scattered. `Some` attenuation multiplies the running colour; `None` absorbs.
pub trait Material {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// Diffuse material: attenuates by `albedo` and scatters around the surface normal.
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
        let mut direction = hit.normal + random_unit_vector(rng);
        if direction.length_squared() < 1e-8 {
            direction = hit.normal;
        }
        Some((self.albedo, Ray::new(hit.point, direction)))
    }
}

/// Reflective material: reflects about the normal, blurred by `fuzz` in 0..=1.
pub struct Metal {
    pub albedo: Colour,
    pub fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Colour, fuzz: f64) -> Self {
        Metal {
            albedo,
            fuzz: fuzz.clamp(0.0, 1.0),
        }
    }
}

impl Material for Metal {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let reflected =
            reflect(ray_in.direction.unit(), hit.normal) + random_unit_vector(rng) * self.fuzz;
        if reflected.dot(hit.normal) > 0.0 {
            Some((self.albedo, Ray::new(hit.point, reflected)))
        } else {
            None
        }
    }
}

/// Glass material with the given refractive index; it does not attenuate.
pub struct Dielectric {
    pub refractive_index: f64,
}

impl Dielectric {
    pub fn new(refractive_index: f64) -> Self {
        Dielectric { refractive_index }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let attenuation = Vec3::new(1.0, 1.0, 1.0);
        let refraction_ratio = if hit.front_face {
            1.0 / self.refractive_index
        } else {
            self.refractive_index
        };
        let unit_direction = ray_in.direction.unit();
        let cos_theta = (-unit_direction).dot(hit.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let r0 = ((1.0 - refraction_ratio) / (1.0 + refraction_ratio)).powi(2);
        let reflect_probability = if cannot_refract {
            1.0
        } else {
            r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
        };
        let direction = if rng.next_f64() < reflect_probability {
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

fn refract(uv: Vec3, n: Vec3, etai_over_etat: f64) -> Vec3 {
    let cos_theta = (-uv).dot(n).min(1.0);
    let r_out_parallel = (uv + n * cos_theta) * etai_over_etat;
    let r_out_perp = n * (-(1.0 - r_out_parallel.length_squared()).max(0.0).sqrt());
    r_out_parallel + r_out_perp
}

fn random_unit_vector(rng: &mut Rng) -> Vec3 {
    loop {
        let p = Vec3::new(
            2.0 * rng.next_f64() - 1.0,
            2.0 * rng.next_f64() - 1.0,
            2.0 * rng.next_f64() - 1.0,
        );
        let len_squared = p.length_squared();
        if len_squared < 1.0 && len_squared > 1e-12 {
            return p.unit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hittable::HitRecord;
    use std::f64::consts::FRAC_1_SQRT_2;
    use std::rc::Rc;

    fn hit_with(material: Rc<dyn Material>) -> HitRecord {
        HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 1.0, 0.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material,
        }
    }

    #[test]
    fn a_diffuse_scatter_attenuates_by_its_albedo() {
        let albedo = Colour::new(0.7, 0.2, 0.1);
        let material = Lambertian::new(albedo);
        let hit = hit_with(Rc::new(Lambertian::new(albedo)));
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut Rng::new(7))
            .expect("scatters");
        assert_eq!(attenuation, albedo);
        assert!(scattered.direction.dot(hit.normal) > 0.0);
    }

    #[test]
    fn a_metal_reflection_mirrors_the_ray_about_the_normal() {
        let material = Metal::new(Colour::new(0.8, 0.8, 0.8), 0.0);
        let hit = hit_with(Rc::new(Metal::new(Colour::new(0.8, 0.8, 0.8), 0.0)));
        let ray = Ray::new(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0),
        );
        let (_, scattered) = material
            .scatter(&ray, &hit, &mut Rng::new(7))
            .expect("reflects");
        assert!((scattered.direction.x - FRAC_1_SQRT_2).abs() < 1e-9);
        assert!((scattered.direction.y - FRAC_1_SQRT_2).abs() < 1e-9);
    }

    #[test]
    fn a_metal_reflection_into_the_surface_is_absorbed() {
        let material = Metal::new(Colour::new(0.8, 0.8, 0.8), 1.0);
        let hit = hit_with(Rc::new(Metal::new(Colour::new(0.8, 0.8, 0.8), 1.0)));
        // Find a seed whose random vector drives this grazing reflection into the surface.
        let ray = Ray::new(
            Vec3::new(0.0, 0.01, 0.0),
            Vec3::new(0.995, -0.1, 0.0).unit(),
        );
        let mut absorbed = false;
        for seed in 1..200 {
            if material.scatter(&ray, &hit, &mut Rng::new(seed)).is_none() {
                absorbed = true;
                break;
            }
        }
        assert!(absorbed);
    }
}
