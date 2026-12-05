//! Render a fixed scene and write it to a PNG or PPM file.

mod camera;
mod hittable;
mod material;
mod plane;
mod png;
mod ray;
mod rng;
mod sphere;
mod triangle;
mod vec3;

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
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

const MAX_BOUNCES: usize = 50;
const SEED: u64 = 0x5EED_1234_5678_9ABC;

/// The image the command line asks for.
struct Settings {
    width: usize,
    height: usize,
    samples: usize,
    output: PathBuf,
    format: Format,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Png,
    Ppm,
}

impl Format {
    /// The format a path's extension names, or `None` when it names neither PNG nor PPM.
    fn from_path(path: &std::path::Path) -> Option<Format> {
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("png") => Some(Format::Png),
            Some("ppm") => Some(Format::Ppm),
            _ => None,
        }
    }
}

const USAGE: &str = "usage: toy-raytracer [--width WIDTH] [--height HEIGHT] [--samples SAMPLES] \
                     [--output PATH] [--format png|ppm]";

/// Read the command line. A repeated option keeps its last value; an explicit format wins over
/// the output path's extension.
fn parse_settings(mut args: impl Iterator<Item = String>) -> Result<Settings, String> {
    let mut width = 400;
    let mut height = 200;
    let mut samples = 16;
    let mut output = PathBuf::from("render.png");
    let mut format = None;
    while let Some(option) = args.next() {
        match option.as_str() {
            "--width" => {
                let value = next_value(&mut args, "--width")?;
                width = value
                    .parse()
                    .map_err(|_| format!("--width needs a number, got {value}"))?;
            }
            "--height" => {
                let value = next_value(&mut args, "--height")?;
                height = value
                    .parse()
                    .map_err(|_| format!("--height needs a number, got {value}"))?;
            }
            "--samples" => {
                let value = next_value(&mut args, "--samples")?;
                samples = value
                    .parse()
                    .map_err(|_| format!("--samples needs a number, got {value}"))?;
            }
            "--output" => output = PathBuf::from(next_value(&mut args, "--output")?),
            "--format" => {
                let value = next_value(&mut args, "--format")?;
                format = Some(match value.as_str() {
                    "png" => Format::Png,
                    "ppm" => Format::Ppm,
                    _ => return Err(format!("unknown format: {value}")),
                });
            }
            _ => return Err(format!("unknown option: {option}")),
        }
    }
    if width < 2 || height < 2 {
        return Err("--width and --height must be at least 2".to_string());
    }
    if samples < 1 {
        return Err("--samples must be at least 1".to_string());
    }
    let format = match format {
        Some(format) => format,
        None => Format::from_path(&output)
            .ok_or_else(|| format!("cannot tell the format of {}", output.display()))?,
    };
    Ok(Settings {
        width,
        height,
        samples,
        output,
        format,
    })
}

fn next_value(args: &mut impl Iterator<Item = String>, option: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{option} needs a value"))
}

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
/// Reports finished rows on standard error as it goes.
fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
    let world = scene();
    let camera = Camera::new(width as f64 / height as f64);
    let mut rng = Rng::new(SEED);
    let mut pixels = Vec::with_capacity(width * height);
    for (index, row) in (0..height).rev().enumerate() {
        for column in 0..width {
            let mut colour = Vec3::new(0.0, 0.0, 0.0);
            for _ in 0..samples {
                let u = (column as f64 + rng.next_f64()) / width as f64;
                let v = (row as f64 + rng.next_f64()) / height as f64;
                colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
            }
            pixels.push(colour / samples as f64);
        }
        let done = index + 1;
        eprint!(
            "\rRendering: {done}/{height} rows ({}%)",
            100 * done / height
        );
    }
    eprintln!();
    pixels
}

/// A channel in 0..=1, gamma corrected and scaled to a byte.
pub(crate) fn to_byte(channel: f64) -> u8 {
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

fn write_output(settings: &Settings, pixels: &[Colour]) -> io::Result<()> {
    let mut out = BufWriter::new(File::create(&settings.output)?);
    match settings.format {
        Format::Png => png::write_png(&mut out, settings.width, settings.height, pixels)?,
        Format::Ppm => write_ppm(&mut out, settings.width, settings.height, pixels)?,
    }
    out.flush()
}

fn main() {
    let settings = match parse_settings(std::env::args().skip(1)) {
        Ok(settings) => settings,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    let pixels = render(settings.width, settings.height, settings.samples);
    if let Err(error) = write_output(&settings, &pixels) {
        eprintln!("cannot write {}: {error}", settings.output.display());
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_row_is_sky() {
        let pixels = render(20, 10, 1);
        assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
    }
}
