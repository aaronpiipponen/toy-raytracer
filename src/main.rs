//! Render a fixed scene and write it to a file as a PNG or PPM image.

mod aabb;
mod camera;
mod hittable;
mod material;
mod png;
mod ray;
mod rng;
// The fixed scene has no plane.
#[allow(dead_code)]
mod plane;
mod sphere;
mod triangle;
mod vec3;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use camera::Camera;
use hittable::{Hittable, HittableList};
use material::{Dielectric, Lambertian, Metal};
use ray::Ray;
use rng::Rng;
use sphere::Sphere;
use triangle::Triangle;
use vec3::{Colour, Vec3};

const SEED: u64 = 7;
const MAX_BOUNCES: usize = 50;

const DEFAULT_WIDTH: usize = 400;
const DEFAULT_HEIGHT: usize = 200;
const DEFAULT_SAMPLES: usize = 16;
const DEFAULT_OUTPUT: &str = "render.png";

const USAGE: &str = "usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]";

#[derive(Clone, Copy)]
enum Format {
    Png,
    Ppm,
}

struct Settings {
    width: usize,
    height: usize,
    samples: usize,
    output: PathBuf,
    format: Format,
}

/// The colour a ray sees: its scattered path attenuated by each material, the sky gradient when it
/// misses.
fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour {
    let mut ray = *ray;
    let mut colour = Vec3::new(1.0, 1.0, 1.0);
    for _ in 0..MAX_BOUNCES {
        if let Some(hit) = world.hit(&ray, 0.001, f64::INFINITY) {
            match hit.material.scatter(&ray, &hit, rng) {
                Some((attenuation, scattered)) => {
                    colour = colour * attenuation;
                    ray = scattered;
                }
                None => return Vec3::new(0.0, 0.0, 0.0),
            }
        } else {
            return colour * sky_colour(&ray);
        }
    }
    Vec3::new(0.0, 0.0, 0.0)
}

/// The background colour along a ray that misses everything.
fn sky_colour(ray: &Ray) -> Colour {
    let t = 0.5 * (ray.direction.unit().y + 1.0);
    Vec3::new(1.0, 1.0, 1.0) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn scene() -> HittableList {
    let mut world = HittableList::default();
    world.add(Box::new(Sphere::new(
        Vec3::new(0.0, 0.0, -1.0),
        0.5,
        Rc::new(Lambertian::new(Colour::new(0.7, 0.3, 0.3))),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(0.0, -100.5, -1.0),
        100.0,
        Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(0.85, -0.25, -1.3),
        0.25,
        Rc::new(Metal::new(Colour::new(0.8, 0.8, 0.8), 0.3)),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(-0.9, -0.2, -1.0),
        0.3,
        Rc::new(Dielectric::new(1.5)),
    )));
    world.add(Box::new(Triangle::new(
        Vec3::new(0.8, 0.0, -1.0),
        Vec3::new(2.0, 0.0, -1.0),
        Vec3::new(0.8, 1.4, -1.0),
        Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
    )));
    world
}

/// Every pixel's colour, row by row from the top. Each pixel averages `samples` jittered rays.
/// Writes the finished row count to `progress` after each row.
fn render(
    width: usize,
    height: usize,
    samples: usize,
    progress: &mut impl Write,
) -> io::Result<Vec<Colour>> {
    let world = scene();
    let camera = Camera::new(width as f64 / height as f64);
    let mut rng = Rng::new(SEED);
    let mut pixels = Vec::with_capacity(width * height);
    let mut completed = 0;
    for row in (0..height).rev() {
        for column in 0..width {
            let mut colour = Vec3::new(0.0, 0.0, 0.0);
            for _ in 0..samples {
                let u = (column as f64 + rng.next_f64()) / (width - 1) as f64;
                let v = (row as f64 + rng.next_f64()) / (height - 1) as f64;
                colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
            }
            pixels.push(colour / samples as f64);
        }
        completed += 1;
        write!(progress, "\r{completed}/{height} rows")?;
        progress.flush()?;
    }
    writeln!(progress)?;
    Ok(pixels)
}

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

/// Resolve the command line into one set of settings before any rendering.
fn parse_args(args: &[String]) -> Result<Settings, String> {
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut samples = DEFAULT_SAMPLES;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut format = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--width" => {
                width = parse_number(args.get(index + 1), "--width", 2)?;
            }
            "--height" => {
                height = parse_number(args.get(index + 1), "--height", 2)?;
            }
            "--samples" => {
                samples = parse_number(args.get(index + 1), "--samples", 1)?;
            }
            "--output" => {
                let value = args.get(index + 1).ok_or("--output needs a value")?;
                output = PathBuf::from(value);
            }
            "--format" => {
                let value = args.get(index + 1).ok_or("--format needs a value")?;
                format = Some(match value.as_str() {
                    "png" => Format::Png,
                    "ppm" => Format::Ppm,
                    other => return Err(format!("unknown format {other}")),
                });
            }
            other => return Err(format!("unknown argument {other}")),
        }
        index += 2;
    }
    let format = resolve_format(format, &output)?;
    Ok(Settings {
        width,
        height,
        samples,
        output,
        format,
    })
}

/// Parse one option value, requiring at least `minimum`.
fn parse_number(value: Option<&String>, option: &str, minimum: usize) -> Result<usize, String> {
    let value = value.ok_or_else(|| format!("{option} needs a value"))?;
    let number = value
        .parse::<usize>()
        .map_err(|_| format!("{option} needs an integer, got {value}"))?;
    if number < minimum {
        return Err(format!("{option} must be at least {minimum}"));
    }
    Ok(number)
}

/// Resolve the format from an explicit option first, then from the output extension.
fn resolve_format(explicit: Option<Format>, output: &Path) -> Result<Format, String> {
    if let Some(format) = explicit {
        return Ok(format);
    }
    match output.extension().and_then(|extension| extension.to_str()) {
        Some("png") => Ok(Format::Png),
        Some("ppm") => Ok(Format::Ppm),
        _ => Err(format!(
            "cannot tell the format from {}; use a .png or .ppm output or --format",
            output.display()
        )),
    }
}

/// Render once and write the image to the resolved output path.
fn run(settings: &Settings) -> io::Result<()> {
    let mut progress = io::stderr().lock();
    let pixels = render(
        settings.width,
        settings.height,
        settings.samples,
        &mut progress,
    )?;
    let mut bytes = Vec::new();
    match settings.format {
        Format::Png => png::write_png(&mut bytes, settings.width, settings.height, &pixels)?,
        Format::Ppm => write_ppm(&mut bytes, settings.width, settings.height, &pixels)?,
    }
    fs::write(&settings.output, bytes)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(settings) => {
            if let Err(error) = run(&settings) {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
        }
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_row_is_sky() {
        let pixels = render(8, 4, 4, &mut io::sink()).expect("render");
        assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
    }

    #[test]
    fn the_same_options_render_the_same_pixels() {
        let first = render(8, 4, 4, &mut io::sink()).expect("render");
        let second = render(8, 4, 4, &mut io::sink()).expect("render");
        assert_eq!(first, second);
    }

    #[test]
    fn more_samples_reduce_the_noise_between_neighbouring_pixels() {
        fn noise(pixels: &[Colour]) -> f64 {
            let mut total = 0.0;
            for row in 0..8 {
                for column in 0..15 {
                    let left = pixels[row * 16 + column];
                    let right = pixels[row * 16 + column + 1];
                    total += (left - right).length();
                }
            }
            total
        }

        let one_sample = noise(&render(16, 8, 1, &mut io::sink()).expect("render"));
        let many_samples = noise(&render(16, 8, 16, &mut io::sink()).expect("render"));
        assert!(
            many_samples < one_sample,
            "16 samples smooth the image more than one"
        );
    }

    #[test]
    fn the_scene_renders_the_triangle_in_the_upper_right() {
        let (width, height) = (200, 100);
        let pixels = render(width, height, 16, &mut io::sink()).expect("render");
        let pixel = pixels[30 * width + 180];
        let camera = Camera::new(width as f64 / height as f64);
        let u = 180.0 / (width - 1) as f64;
        let v = (height - 1 - 30) as f64 / (height - 1) as f64;
        let sky = sky_colour(&camera.ray(u, v));
        assert!(
            (pixel - sky).length() > 0.1,
            "the triangle covers the sky at column 180, row 30: {pixel:?}"
        );
    }
}
