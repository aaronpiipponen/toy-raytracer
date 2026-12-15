//! Materials: how a ray scatters when it hits a surface.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// A surface material: how an incoming ray scatters, or nothing when it is absorbed.
pub trait Material {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A diffuse material that scatters a ray in a random direction around the surface normal.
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

/// A metal material that reflects a ray about the surface normal, blurred by a fuzz factor in 0..=1.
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

/// A glass material that refracts by its refractive index and does not attenuate.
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
        let unit_direction = ray_in.direction.unit();
        let normal = hit.normal;
        let ratio = if hit.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };
        let cos_theta = (-unit_direction).dot(normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        let scattered = if ratio * sin_theta > 1.0 || schlick(cos_theta, ratio) > rng.next_f64() {
            reflect(unit_direction, normal)
        } else {
            refract(unit_direction, normal, ratio)
        };
        Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, scattered)))
    }
}

fn refract(v: Vec3, n: Vec3, eta: f64) -> Vec3 {
    let cos_theta = (-v).dot(n);
    let r_out_perp = (v + n * cos_theta) * eta;
    let r_out_parallel = n * (-(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt());
    r_out_perp + r_out_parallel
}

fn schlick(cos_theta: f64, ratio: f64) -> f64 {
    let r0 = (1.0 - ratio) / (1.0 + ratio);
    let r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v - n * (2.0 * v.dot(n))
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
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Lambertian::new(albedo)),
        };
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        for _ in 0..3 {
            let (attenuation, scattered) = material
                .scatter(&ray_in, &hit, &mut rng)
                .expect("a diffuse ray scatters");
            assert_eq!(attenuation, albedo);
            assert!(scattered.direction.dot(hit.normal) > 0.0);
            assert_eq!(scattered.origin, hit.point);
        }
    }

    #[test]
    fn a_metal_with_no_fuzz_reflects_about_the_normal() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Metal::new(albedo, 0.0)),
        };
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("the reflection leaves the surface");
        assert_eq!(attenuation, albedo);
        assert_eq!(scattered.origin, hit.point);
        let expected = Vec3::new(0.0, 0.0, 1.0);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn a_metal_reflection_into_the_surface_is_absorbed() {
        let albedo = Colour::new(0.8, 0.8, 0.8);
        let material = Metal::new(albedo, 0.0);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, -1.0),
            front_face: false,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Metal::new(albedo, 0.0)),
        };
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        assert!(material.scatter(&ray_in, &hit, &mut rng).is_none());
    }

    #[test]
    fn glass_refracts_a_ray_entering_at_45_degrees_toward_the_normal() {
        let material = Dielectric::new(1.5);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Dielectric::new(1.5)),
        };
        let ray_in = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.7071067811865476, 0.0, -0.7071067811865476),
        );
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a glass ray scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert_eq!(scattered.origin, hit.point);
        let expected = Vec3::new(0.4714045207910317, 0.0, -0.8819171036881969);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn glass_reflects_inside_at_more_than_the_critical_angle() {
        let material = Dielectric::new(1.5);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, -1.0),
            front_face: false,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Dielectric::new(1.5)),
        };
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.8, 0.0, 0.6));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a glass ray scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert_eq!(scattered.origin, hit.point);
        let expected = Vec3::new(0.8, 0.0, -0.6);
        assert!((scattered.direction.x - expected.x).abs() < 1e-9);
        assert!((scattered.direction.y - expected.y).abs() < 1e-9);
        assert!((scattered.direction.z - expected.z).abs() < 1e-9);
    }

    #[test]
    fn glass_passes_a_head_on_ray_straight_through() {
        let material = Dielectric::new(1.5);
        let hit = HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, -1.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: Rc::new(Dielectric::new(1.5)),
        };
        let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray_in, &hit, &mut rng)
            .expect("a glass ray scatters");
        assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
        assert_eq!(scattered.origin, hit.point);
        assert!(scattered.direction.x.abs() < 1e-9);
        assert!(scattered.direction.y.abs() < 1e-9);
        assert!((scattered.direction.z + 1.0).abs() < 1e-9);
    }
}
