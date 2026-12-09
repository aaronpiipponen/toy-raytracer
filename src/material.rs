//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    /// Return the attenuation and the scattered ray, or nothing when the ray is absorbed.
    ///
    /// The scattered ray starts at the hit point and the attenuation multiplies the colour
    /// the ray has accumulated so far.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse material that scatters in a random direction around the surface normal.
pub struct Lambertian {
    pub albedo: Colour,
}

impl Lambertian {
    /// Create a diffuse material with an albedo.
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

/// A metal material that reflects about the normal, blurred by a fuzz factor in 0..=1.
pub struct Metal {
    pub albedo: Colour,
    pub fuzz: f64,
}

impl Metal {
    /// Create a metal material with an albedo and a fuzz factor in 0..=1.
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

/// A glass material that refracts by its refractive index and reflects at total internal reflection
/// or at a grazing angle.
pub struct Dielectric {
    pub refractive_index: f64,
}

impl Dielectric {
    /// Create a glass material with a refractive index.
    pub fn new(refractive_index: f64) -> Self {
        Dielectric { refractive_index }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let refraction_ratio = if hit.front_face {
            1.0 / self.refractive_index
        } else {
            self.refractive_index
        };
        let normal = hit.normal;
        let unit_direction = ray_in.direction.unit();
        let cos_theta = (-unit_direction).dot(normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let direction =
            if cannot_refract || reflectance(cos_theta, refraction_ratio) > rng.next_f64() {
                reflect(unit_direction, normal)
            } else {
                refract(unit_direction, normal, refraction_ratio)
            };
        Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
}

fn refract(unit_direction: Vec3, normal: Vec3, refraction_ratio: f64) -> Vec3 {
    let cos_theta = (-unit_direction).dot(normal).min(1.0);
    let r_out_perp = (unit_direction + normal * cos_theta) * refraction_ratio;
    let r_out_parallel = normal * -(1.0 - r_out_perp.dot(r_out_perp)).sqrt();
    r_out_perp + r_out_parallel
}

fn reflectance(cosine: f64, refraction_ratio: f64) -> f64 {
    let r0 = ((1.0 - refraction_ratio) / (1.0 + refraction_ratio)).powi(2);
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

    fn a_hit(
        ray_in: &Ray,
        point: Vec3,
        outward_normal: Vec3,
        material: Rc<dyn Material>,
    ) -> HitRecord {
        HitRecord::new(ray_in, 1.0, point, outward_normal, material, 0.0, 0.0)
    }

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let material = Lambertian::new(albedo);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = a_hit(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Lambertian::new(albedo)),
        );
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
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = a_hit(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Metal::new(albedo, 0.0)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a metal reflects");
        assert_eq!(attenuation, albedo);
        let expected = Vec3::new(0.0, 0.0, 1.0);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_metal_with_full_fuzz_sometimes_absorbs_a_scattered_ray() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 1.0);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.8, 0.0, -0.6).unit());
        let hit = a_hit(
            &ray_in,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Metal::new(albedo, 1.0)),
        );
        let mut rng = Rng::new(7);
        let mut absorbed = false;
        for _ in 0..64 {
            match material.scatter(&ray_in, &hit, &mut rng) {
                Some((attenuation, scattered)) => {
                    assert_eq!(attenuation, albedo);
                    assert!(scattered.direction.dot(hit.normal) > 0.0);
                }
                None => absorbed = true,
            }
        }
        assert!(
            absorbed,
            "a full-fuzz metal scatters some rays into the surface"
        );
    }

    fn assert_close(actual: Vec3, expected: Vec3) {
        assert!(
            (actual.x - expected.x).abs() < 1e-9
                && (actual.y - expected.y).abs() < 1e-9
                && (actual.z - expected.z).abs() < 1e-9,
            "expected {expected:?}, got {actual:?}"
        );
    }

    #[test]
    fn glass_reflects_a_ray_hitting_from_inside_at_total_internal_reflection() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 1.0).unit());
        let hit = a_hit(
            &ray_in,
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert_close(scattered.direction, Vec3::new(1.0, 0.0, -1.0).unit());
    }

    #[test]
    fn glass_bends_a_ray_entering_at_an_angle() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -1.0).unit());
        let hit = a_hit(
            &ray_in,
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert_close(
            scattered.direction,
            Vec3::new(0.4714045207910317, 0.0, -0.8819171036881969),
        );
    }

    #[test]
    fn glass_reflects_at_a_grazing_angle() {
        let material = Dielectric::new(1.5);
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -0.02).unit());
        let hit = a_hit(
            &ray_in,
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Rc::new(Dielectric::new(1.5)),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert_close(scattered.direction, Vec3::new(1.0, 0.0, 0.02).unit());
    }
}
