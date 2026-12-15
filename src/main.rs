//! Render a fixed scene and write it to a file as a PNG or PPM image.

mod aabb;
mod camera;
mod hittable;
#[allow(dead_code)]
mod plane;
mod png;
mod ray;
// Seeded randomness.
#[allow(dead_code)]
mod rng;
mod sphere;
mod triangle;
mod vec3;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

use camera::Camera;
use hittable::{Hittable, HittableList};
use ray::Ray;
use sphere::Sphere;
use triangle::Triangle;
use vec3::{Colour, Vec3};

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

/// The colour seen along a ray: the surface normal where it hits, the sky gradient otherwise.
fn ray_colour(ray: &Ray, world: &dyn Hittable) -> Colour {
    if let Some(hit) = world.hit(ray, 0.001, f64::INFINITY) {
        return (hit.normal + Vec3::new(1.0, 1.0, 1.0)) * 0.5;
    }
    let t = 0.5 * (ray.direction.unit().y + 1.0);
    Vec3::new(1.0, 1.0, 1.0) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn scene() -> HittableList {
    let mut world = HittableList::default();
    world.add(Box::new(Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5)));
    world.add(Box::new(Sphere::new(Vec3::new(0.0, -100.5, -1.0), 100.0)));
    world.add(Box::new(Triangle::new(
        Vec3::new(-2.7, 0.6, -3.0),
        Vec3::new(-1.8, 0.6, -3.0),
        Vec3::new(-2.25, 1.3, -3.0),
    )));
    world
}

/// Every pixel's colour, row by row from the top.
///
/// Each pixel averages `samples` rays. Rendering reports the rows done on standard error.
fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
    let world = scene();
    let camera = Camera::new(width as f64 / height as f64);
    let mut pixels = Vec::with_capacity(width * height);
    for row in (0..height).rev() {
        for column in 0..width {
            let u = column as f64 / (width - 1) as f64;
            let v = row as f64 / (height - 1) as f64;
            let ray = camera.ray(u, v);
            let mut colour = Colour::new(0.0, 0.0, 0.0);
            for _ in 0..samples {
                colour = colour + ray_colour(&ray, &world);
            }
            pixels.push(colour / samples as f64);
        }
        let done = height - row;
        eprint!("\r{done}/{height} rows");
        let _ = io::stderr().flush();
    }
    eprintln!();
    pixels
}

pub(crate) fn to_byte(channel: f64) -> u8 {
    (255.999 * channel.clamp(0.0, 1.0)) as u8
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

fn parse_args(args: &[String]) -> Result<Settings, String> {
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut samples = DEFAULT_SAMPLES;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut explicit_format: Option<Format> = None;

    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        let value = |index: usize| -> Result<&String, String> {
            args.get(index + 1)
                .ok_or_else(|| format!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--width" => {
                let raw = value(index)?;
                width = parse_dimension(raw, "--width")?;
                index += 1;
            }
            "--height" => {
                let raw = value(index)?;
                height = parse_dimension(raw, "--height")?;
                index += 1;
            }
            "--samples" => {
                let raw = value(index)?;
                samples = raw
                    .parse::<usize>()
                    .map_err(|_| format!("bad value for --samples: {raw}"))?;
                if samples < 1 {
                    return Err(format!("bad value for --samples: {raw}"));
                }
                index += 1;
            }
            "--output" => {
                let raw = value(index)?;
                output = PathBuf::from(raw);
                index += 1;
            }
            "--format" => {
                let raw = value(index)?;
                explicit_format = Some(match raw.as_str() {
                    "png" => Format::Png,
                    "ppm" => Format::Ppm,
                    _ => return Err(format!("bad value for --format: {raw}")),
                });
                index += 1;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        index += 1;
    }

    let format = resolve_format(explicit_format, &output)?;
    Ok(Settings {
        width,
        height,
        samples,
        output,
        format,
    })
}

fn parse_dimension(raw: &str, option: &str) -> Result<usize, String> {
    let value = raw
        .parse::<usize>()
        .map_err(|_| format!("bad value for {option}: {raw}"))?;
    if value < 2 {
        return Err(format!("bad value for {option}: {raw}"));
    }
    Ok(value)
}

fn resolve_format(explicit: Option<Format>, output: &Path) -> Result<Format, String> {
    if let Some(format) = explicit {
        return Ok(format);
    }
    match output.extension().and_then(|ext| ext.to_str()) {
        Some("png") => Ok(Format::Png),
        Some("ppm") => Ok(Format::Ppm),
        _ => Err(format!(
            "unrecognised extension for output {}",
            output.display()
        )),
    }
}

fn run(settings: &Settings) -> io::Result<()> {
    let pixels = render(settings.width, settings.height, settings.samples);
    let mut bytes = Vec::new();
    match settings.format {
        Format::Png => png::write_png(&mut bytes, settings.width, settings.height, &pixels)?,
        Format::Ppm => write_ppm(&mut bytes, settings.width, settings.height, &pixels)?,
    }
    fs::write(&settings.output, bytes)
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();
    let settings = match parse_args(&args) {
        Ok(settings) => settings,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            process::exit(2);
        }
    };
    if let Err(error) = run(&settings) {
        eprintln!("error: {error}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_center_pixel_shows_the_sphere_facing_the_camera() {
        let pixels = render(200, 100, 16);
        let center = pixels[(100 / 2) * 200 + 200 / 2];
        assert!(center.z > 0.9, "the normal faces the camera: {center:?}");
    }

    #[test]
    fn the_top_row_is_sky() {
        let pixels = render(200, 100, 16);
        assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
    }
}
