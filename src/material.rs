//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    /// Return the attenuation and the scattered ray, or `None` when the ray is absorbed.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A matte material that scatters in random directions around the surface normal.
pub struct Lambertian {
    pub albedo: Colour,
}

impl Lambertian {
    /// A diffuse material that attenuates by `albedo`.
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

/// A mirror-like material that reflects about the normal, blurred by its fuzz factor.
pub struct Metal {
    pub albedo: Colour,
    /// The blur factor, in 0..=1.
    pub fuzz: f64,
}

impl Metal {
    /// A metal material that attenuates by `albedo` and is blurred by `fuzz`, a factor in 0..=1.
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

/// A clear material that refracts by its refractive index and reflects by total internal
/// reflection or Schlick's approximation.
pub struct Dielectric {
    pub refractive_index: f64,
}

impl Dielectric {
    /// A glass material with the given refractive index.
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

fn refract(unit_direction: Vec3, normal: Vec3, ratio: f64) -> Vec3 {
    let cos_theta = (-unit_direction).dot(normal).min(1.0);
    let perpendicular = (unit_direction + normal * cos_theta) * ratio;
    let parallel = -normal * (1.0 - perpendicular.dot(perpendicular)).sqrt();
    perpendicular + parallel
}

fn schlick(cosine: f64, refractive_index: f64) -> f64 {
    let r0 = (1.0 - refractive_index) / (1.0 + refractive_index);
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
    use std::f64::consts::FRAC_1_SQRT_2;
    use std::rc::Rc;

    use super::*;

    fn record(ray: &Ray, outward_normal: Vec3, material: Rc<dyn Material>) -> HitRecord {
        HitRecord::new(
            ray,
            1.0,
            Vec3::new(0.0, 0.0, -1.0),
            outward_normal,
            0.0,
            0.0,
            material,
        )
    }

    #[test]
    fn a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface() {
        let albedo = Colour::new(0.7, 0.3, 0.3);
        let material: Rc<dyn Material> = Rc::new(Lambertian::new(albedo));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = material
                .scatter(&ray, &hit, &mut rng)
                .expect("a diffuse material scatters");
            assert_eq!(attenuation, albedo);
            assert!(
                scattered.direction.dot(hit.normal) > 0.0,
                "the scattered ray leaves the surface: {:?}",
                scattered.direction
            );
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material: Rc<dyn Material> = Rc::new(Metal::new(albedo, 0.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("a metal reflects");
        assert_eq!(attenuation, albedo);
        let expected = Vec3::new(0.0, 0.0, 1.0);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_metal_reflection_blurred_into_the_surface_is_absorbed() {
        let material: Rc<dyn Material> = Rc::new(Metal::new(Colour::new(0.8, 0.8, 0.8), 1.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -0.001));
        let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
        let mut rng = Rng::new(7);
        assert!(material.scatter(&ray, &hit, &mut rng).is_none());
    }

    #[test]
    fn a_glass_ray_entering_at_an_angle_bends_toward_the_normal() {
        let material: Rc<dyn Material> = Rc::new(Dielectric::new(1.5));
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2),
        );
        let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        let sin_theta = FRAC_1_SQRT_2 / 1.5;
        assert!((scattered.direction.x - sin_theta).abs() < 1e-9);
        assert!(scattered.direction.y.abs() < 1e-9);
        assert!((scattered.direction.z + (1.0 - sin_theta * sin_theta).sqrt()).abs() < 1e-9);
    }

    #[test]
    fn a_glass_ray_inside_past_the_critical_angle_is_reflected() {
        let material: Rc<dyn Material> = Rc::new(Dielectric::new(1.5));
        let angle = 50.0_f64.to_radians();
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(angle.sin(), 0.0, angle.cos()),
        );
        let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("glass scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert!((scattered.direction.x - angle.sin()).abs() < 1e-9);
        assert!(scattered.direction.y.abs() < 1e-9);
        assert!((scattered.direction.z + angle.cos()).abs() < 1e-9);
    }
}
