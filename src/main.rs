//! Render a fixed scene and write it to standard output as a PPM image.

mod camera;
mod hittable;
mod material;
mod plane;
mod ray;
mod rng;
mod sphere;
mod triangle;
mod vec3;

use std::io::{self, Write};
use std::rc::Rc;

use camera::Camera;
use hittable::{Hittable, HittableList};
use material::{Dielectric, Lambertian, Metal};
use plane::Plane;
use ray::Ray;
use rng::Rng;
use sphere::Sphere;
use triangle::Triangle;
use vec3::{Colour, Vec3};

const WIDTH: usize = 200;
const HEIGHT: usize = 100;
const SAMPLES: usize = 16;
const MAX_BOUNCES: usize = 50;
const SEED: u64 = 0x5EED_1234_5678_9ABC;

/// The colour seen along a ray: a surface scatters it, a miss fades to the sky.
fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour {
    let mut current = *ray;
    let mut colour = Vec3::new(1.0, 1.0, 1.0);
    for _ in 0..MAX_BOUNCES {
        let Some(hit) = world.hit(&current, 0.001, f64::INFINITY) else {
            return colour * sky(&current);
        };
        let Some((attenuation, scattered)) = hit.material.scatter(&current, &hit, rng) else {
            return Vec3::new(0.0, 0.0, 0.0);
        };
        colour = colour * attenuation;
        current = scattered;
    }
    Vec3::new(0.0, 0.0, 0.0)
}

/// The colour of a ray that leaves the scene: a vertical blue-to-white gradient.
fn sky(ray: &Ray) -> Colour {
    let t = 0.5 * (ray.direction.unit().y + 1.0);
    Vec3::new(1.0, 1.0, 1.0) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn scene() -> HittableList {
    let mut world = HittableList::default();
    world.add(Box::new(Sphere::new(
        Vec3::new(0.0, 0.0, -1.0),
        0.5,
        Rc::new(Lambertian::new(Vec3::new(0.8, 0.25, 0.2))),
    )));
    world.add(Box::new(Plane::new(
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Rc::new(Lambertian::new(Vec3::new(0.75, 0.75, 0.75))),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(0.9, -0.25, -1.0),
        0.25,
        Rc::new(Metal::new(Vec3::new(0.8, 0.8, 0.8), 0.05)),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(-0.9, -0.3, -1.0),
        0.2,
        Rc::new(Dielectric::new(1.5)),
    )));
    world.add(Box::new(Triangle::new(
        Vec3::new(-3.0, -0.5, -3.0),
        Vec3::new(3.0, -0.5, -3.0),
        Vec3::new(0.0, 2.2, -3.0),
        Rc::new(Lambertian::new(Vec3::new(0.2, 0.6, 0.55))),
    )));
    world
}

/// Every pixel's colour, row by row from the top, averaging `samples` jittered rays per pixel.
fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
    let world = scene();
    let camera = Camera::new(width as f64 / height as f64);
    let mut rng = Rng::new(SEED);
    let mut pixels = Vec::with_capacity(width * height);
    for row in (0..height).rev() {
        for column in 0..width {
            let mut colour = Vec3::new(0.0, 0.0, 0.0);
            for _ in 0..samples {
                let u = (column as f64 + rng.next_f64()) / width as f64;
                let v = (row as f64 + rng.next_f64()) / height as f64;
                colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
            }
            pixels.push(colour / samples as f64);
        }
    }
    pixels
}

fn to_byte(channel: f64) -> u8 {
    (255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8
}

fn write_ppm(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    writeln!(out, "P3\n{width} {height}\n255")?;
    for pixel in pixels {
        writeln!(
            out,
            "{} {} {}",
            to_byte(pixel.x),
            to_byte(pixel.y),
            to_byte(pixel.z)
        )?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let pixels = render(WIDTH, HEIGHT, SAMPLES);
    write_ppm(&mut io::stdout().lock(), WIDTH, HEIGHT, &pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_row_is_sky() {
        let pixels = render(WIDTH, HEIGHT, 1);
        assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
    }
}
