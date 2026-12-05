//! Surface materials: how a ray that hits a surface scatters.

use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Colour, Vec3};

/// The colour a surface reflects and the ray it sends on its way.
pub trait Material {
    /// Scatter `ray_in` at `hit`. `None` absorbs the ray; `Some` returns the attenuation and the
    /// scattered ray and never attenuates to a negative value.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
}

/// A matte surface that scatters in a random direction around the normal.
pub struct Lambertian {
    /// The fraction of light the surface reflects, per channel in 0..=1.
    pub albedo: Colour,
}

impl Lambertian {
    /// A diffuse surface with the given albedo.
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

/// A mirror-like surface that reflects with a little blur.
pub struct Metal {
    /// The fraction of light the surface reflects, per channel in 0..=1.
    pub albedo: Colour,
    /// How far the reflection may wander from the mirror direction, in 0..=1.
    pub fuzz: f64,
}

impl Metal {
    /// A metal surface with the given albedo and fuzz.
    pub fn new(albedo: Colour, fuzz: f64) -> Self {
        Metal { albedo, fuzz }
    }
}

impl Material for Metal {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let direction =
            reflect(ray_in.direction.unit(), hit.normal) + random_unit_vector(rng) * self.fuzz;
        if direction.dot(hit.normal) <= 0.0 {
            return None;
        }
        Some((self.albedo, Ray::new(hit.point, direction)))
    }
}

/// Clear glass that refracts, and reflects at grazing angles and on total internal reflection.
pub struct Dielectric {
    /// The index of refraction relative to air; 1 is no bending.
    pub refractive_index: f64,
}

impl Dielectric {
    /// Glass with the given refractive index.
    pub fn new(refractive_index: f64) -> Self {
        Dielectric { refractive_index }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
        let unit = ray_in.direction.unit();
        let entering = hit.front_face;
        let normal = hit.normal;
        let ratio = if entering {
            1.0 / self.refractive_index
        } else {
            self.refractive_index
        };
        let cos_theta = -unit.dot(normal);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        let direction = if ratio * sin_theta > 1.0 || rng.next_f64() < schlick(cos_theta, ratio) {
            reflect(unit, normal)
        } else {
            let perpendicular = (unit + normal * cos_theta) * ratio;
            perpendicular + normal * -(1.0 - perpendicular.dot(perpendicular)).sqrt()
        };
        Some((Vec3::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
    }
}

/// Reflect `direction` about `normal`, which must be a unit vector.
fn reflect(direction: Vec3, normal: Vec3) -> Vec3 {
    direction - normal * (2.0 * direction.dot(normal))
}

/// A vector of length 1 pointing in a uniformly random direction.
fn random_unit_vector(rng: &mut Rng) -> Vec3 {
    loop {
        let candidate = Vec3::new(
            rng.next_f64() * 2.0 - 1.0,
            rng.next_f64() * 2.0 - 1.0,
            rng.next_f64() * 2.0 - 1.0,
        );
        let length_squared = candidate.dot(candidate);
        if length_squared > 1e-12 && length_squared <= 1.0 {
            return candidate / length_squared.sqrt();
        }
    }
}

/// Schlick's approximation of the reflectance at a glass boundary.
fn schlick(cos_theta: f64, ratio: f64) -> f64 {
    let r0 = ((1.0 - ratio) / (1.0 + ratio)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit_at_origin(normal: Vec3) -> HitRecord {
        HitRecord {
            t: 1.0,
            point: Vec3::new(0.0, 0.0, 0.0),
            normal,
            front_face: true,
            u: 0.0,
            v: 0.0,
            material: std::rc::Rc::new(Lambertian::new(Vec3::new(0.5, 0.5, 0.5))),
        }
    }

    #[test]
    fn a_diffuse_scatter_keeps_the_albedo_and_starts_at_the_hit() {
        let material = Lambertian::new(Vec3::new(0.2, 0.4, 0.6));
        let hit = hit_at_origin(Vec3::new(0.0, 0.0, 1.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("diffuse always scatters");
        assert_eq!(attenuation, material.albedo);
        assert_eq!(scattered.origin, hit.point);
    }

    #[test]
    fn a_metal_scatter_reflects_the_incoming_direction() {
        let material = Metal::new(Vec3::new(1.0, 1.0, 1.0), 0.0);
        let hit = hit_at_origin(Vec3::new(0.0, 1.0, 0.0));
        let incoming = Vec3::new(1.0, -1.0, 0.0).unit();
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), incoming);
        let mut rng = Rng::new(7);
        let (_, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("the reflection leaves the surface");
        assert!((scattered.direction - Vec3::new(1.0, 1.0, 0.0).unit()).length() < 1e-12);
    }

    #[test]
    fn a_metal_reflection_into_the_surface_is_absorbed() {
        let material = Metal::new(Vec3::new(1.0, 1.0, 1.0), 0.0);
        let hit = hit_at_origin(Vec3::new(0.0, 1.0, 0.0));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let mut rng = Rng::new(7);
        assert!(material.scatter(&ray, &hit, &mut rng).is_none());
    }

    #[test]
    fn glass_reflects_a_ray_that_hits_from_inside_at_a_steep_angle() {
        let material = Dielectric::new(1.5);
        let mut hit = hit_at_origin(Vec3::new(0.0, 0.0, 1.0));
        hit.front_face = false;
        let incoming = Vec3::new(0.866_025_4, 0.0, -0.5);
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), incoming);
        let mut rng = Rng::new(7);
        let (attenuation, scattered) = material
            .scatter(&ray, &hit, &mut rng)
            .expect("glass always scatters");
        assert_eq!(attenuation, Vec3::new(1.0, 1.0, 1.0));
        assert!((scattered.direction - Vec3::new(0.866_025_4, 0.0, 0.5).unit()).length() < 1e-9);
    }
}
