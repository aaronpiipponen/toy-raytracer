//! Render a fixed scene and write it to a file as a PNG or PPM image.

mod camera;
mod hittable;
mod png;
mod ray;
// Seeded randomness for scattering and sampling.
#[allow(dead_code)]
mod rng;
mod sphere;
mod vec3;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use camera::Camera;
use hittable::{Hittable, HittableList};
use ray::Ray;
use sphere::Sphere;
use vec3::{Colour, Vec3};

const DEFAULT_WIDTH: usize = 400;
const DEFAULT_HEIGHT: usize = 200;
const DEFAULT_SAMPLES: usize = 16;
const DEFAULT_OUTPUT: &str = "render.png";

const USAGE: &str = "usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]";

/// The image format of the output file.
#[derive(Clone, Copy)]
enum Format {
    Png,
    Ppm,
}

/// One resolved set of options for a single render.
struct Settings {
    width: usize,
    height: usize,
    samples: usize,
    output: PathBuf,
    format: Format,
}

/// Return the surface normal where the ray hits, or the sky gradient otherwise.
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
    world
}

/// Return every pixel's colour, row by row from the top, averaging `samples` rays per pixel.
/// Report the share of rows done on standard error as each row finishes.
fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
    let world = scene();
    let camera = Camera::new(width as f64 / height as f64);
    let mut pixels = Vec::with_capacity(width * height);
    for (rows_done, row) in (0..height).rev().enumerate() {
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
        let percent = (rows_done + 1) * 100 / height;
        eprint!("\r{percent:3}%");
    }
    eprintln!();
    pixels
}

/// Convert a channel in 0..=1 to an 8-bit value.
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

/// Resolve the arguments into one set of settings, or explain the first bad one.
fn parse_args(args: &[String]) -> Result<Settings, String> {
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut samples = DEFAULT_SAMPLES;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut explicit_format = None;

    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        match option {
            "--width" => {
                let value = option_value(args, index, option)?;
                width = parse_pixels(value, option)?;
            }
            "--height" => {
                let value = option_value(args, index, option)?;
                height = parse_pixels(value, option)?;
            }
            "--samples" => {
                let value = option_value(args, index, option)?;
                samples = parse_samples(value)?;
            }
            "--output" => {
                let value = option_value(args, index, option)?;
                output = PathBuf::from(value);
            }
            "--format" => {
                let value = option_value(args, index, option)?;
                explicit_format = Some(parse_format(value)?);
            }
            _ => return Err(format!("unknown argument: {option}")),
        }
        index += 2;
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

/// Return the argument following `index`, or an error naming the option that lacks a value.
fn option_value<'a>(args: &'a [String], index: usize, option: &str) -> Result<&'a str, String> {
    args.get(index + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {option}"))
}

/// Parse an image dimension, which must be at least 2 so the viewport spans a non-empty interval.
fn parse_pixels(value: &str, option: &str) -> Result<usize, String> {
    let pixels = value
        .parse::<usize>()
        .map_err(|_| format!("invalid value for {option}: {value}"))?;
    if pixels < 2 {
        return Err(format!("{option} must be at least 2: {value}"));
    }
    Ok(pixels)
}

/// Parse the per-pixel sample count, which must be at least 1.
fn parse_samples(value: &str) -> Result<usize, String> {
    let samples = value
        .parse::<usize>()
        .map_err(|_| format!("invalid value for --samples: {value}"))?;
    if samples < 1 {
        return Err(format!("--samples must be at least 1: {value}"));
    }
    Ok(samples)
}

/// Parse an explicit `--format` value.
fn parse_format(value: &str) -> Result<Format, String> {
    match value {
        "png" => Ok(Format::Png),
        "ppm" => Ok(Format::Ppm),
        _ => Err(format!("unknown format: {value}")),
    }
}

/// Resolve the explicit format, or the format named by the output file's extension.
fn resolve_format(explicit: Option<Format>, output: &Path) -> Result<Format, String> {
    if let Some(format) = explicit {
        return Ok(format);
    }
    match output.extension() {
        Some(extension) if extension == "png" => Ok(Format::Png),
        Some(extension) if extension == "ppm" => Ok(Format::Ppm),
        _ => Err(format!(
            "cannot tell the image format from the output path: {}",
            output.display()
        )),
    }
}

/// Render the scene and write the image to the configured path.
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
