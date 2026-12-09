//! Render a fixed scene and write it to a file as a PNG or PPM image.

mod aabb;
mod camera;
mod hittable;
mod material;
mod png;
// The fixed scene holds no plane, so nothing constructs one.
#[allow(dead_code)]
mod plane;
mod ray;
mod rng;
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

const DEFAULT_WIDTH: usize = 400;
const DEFAULT_HEIGHT: usize = 200;
const DEFAULT_SAMPLES: usize = 16;
const DEFAULT_OUTPUT: &str = "render.png";
const SEED: u64 = 7;
const MAX_BOUNCES: usize = 50;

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

/// The colour a ray sees: its scattered path attenuated by each material, the sky gradient when it
/// misses, and black when it reaches the bounce limit.
fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour {
    let mut ray = *ray;
    let mut colour = Vec3::new(1.0, 1.0, 1.0);
    for _ in 0..MAX_BOUNCES {
        let Some(hit) = world.hit(&ray, 0.001, f64::INFINITY) else {
            return colour * sky_colour(&ray);
        };
        match hit.material.scatter(&ray, &hit, rng) {
            Some((attenuation, scattered)) => {
                colour = colour * attenuation;
                ray = scattered;
            }
            None => return Vec3::new(0.0, 0.0, 0.0),
        }
    }
    Vec3::new(0.0, 0.0, 0.0)
}

/// The sky gradient a ray sees when it hits nothing.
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
        Vec3::new(-0.85, -0.25, -1.3),
        0.25,
        Rc::new(Dielectric::new(1.5)),
    )));
    world.add(Box::new(Triangle::new(
        Vec3::new(-1.6, -0.4, -1.0),
        Vec3::new(-0.8, -0.4, -1.0),
        Vec3::new(-1.2, 0.4, -1.0),
        Rc::new(Lambertian::new(Colour::new(0.2, 0.4, 0.8))),
    )));
    world
}

/// Return every pixel's colour, row by row from the top, averaging `samples` rays per pixel.
/// Report the share of rows done on standard error as each row finishes.
fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
    let world = scene();
    let camera = Camera::new(width as f64 / height as f64);
    let mut rng = Rng::new(SEED);
    let mut pixels = Vec::with_capacity(width * height);
    for (rows_done, row) in (0..height).rev().enumerate() {
        for column in 0..width {
            let mut colour = Colour::new(0.0, 0.0, 0.0);
            for _ in 0..samples {
                let u = (column as f64 + rng.next_f64()) / width as f64;
                let v = (row as f64 + rng.next_f64()) / height as f64;
                colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
            }
            pixels.push(colour / samples as f64);
        }
        let percent = (rows_done + 1) * 100 / height;
        eprint!("\r{percent:3}%");
    }
    eprintln!();
    pixels
}

/// Convert a channel in 0..=1 to an 8-bit value with gamma 2 applied.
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

    const WIDTH: usize = 200;
    const HEIGHT: usize = 100;

    #[test]
    fn the_center_pixel_shows_the_diffuse_sphere() {
        let pixels = render(WIDTH, HEIGHT, 16);
        let center = pixels[(HEIGHT / 2) * WIDTH + WIDTH / 2];
        assert!(
            center.x > center.z,
            "the red diffuse sphere dominates the centre: {center:?}"
        );
    }

    #[test]
    fn the_top_row_is_sky() {
        let pixels = render(WIDTH, HEIGHT, 16);
        assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
    }

    #[test]
    fn the_triangle_pixel_hits_the_triangle_in_the_scene() {
        let world = scene();
        let camera = Camera::new(WIDTH as f64 / HEIGHT as f64);
        // Column 40, output row 50 lies inside the triangle's image region.
        let row = HEIGHT - 1 - 50;
        let ray = camera.ray(40.0 / (WIDTH - 1) as f64, row as f64 / (HEIGHT - 1) as f64);
        let hit = world
            .hit(&ray, 0.001, f64::INFINITY)
            .expect("the triangle pixel hits the triangle");
        assert!(
            (hit.point.z + 1.0).abs() < 1e-9,
            "the hit lies on the triangle's plane"
        );
        assert!(
            (hit.normal - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-9,
            "the triangle faces the camera"
        );
        assert!(
            ray.direction.dot(hit.normal) < 0.0,
            "the recorded normal points against the ray"
        );
    }

    #[test]
    fn the_same_options_render_identical_pixels() {
        assert_eq!(render(4, 2, 4), render(4, 2, 4));
    }

    #[test]
    fn the_sample_count_changes_the_pixels() {
        assert_ne!(render(2, 2, 1), render(2, 2, 16));
    }

    #[test]
    fn the_written_image_has_a_complete_header_and_pixel_lines() {
        let pixels = render(WIDTH, HEIGHT, 1);
        let mut buffer = Vec::new();
        write_ppm(&mut buffer, WIDTH, HEIGHT, &pixels).expect("the image is written");
        let text = String::from_utf8(buffer).expect("the image is text");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3 + WIDTH * HEIGHT);
        assert_eq!(lines[0], "P3");
        let size_line = format!("{WIDTH} {HEIGHT}");
        assert_eq!(lines[1], size_line);
        assert_eq!(lines[2], "255");
        for line in &lines[3..] {
            let channels: Vec<u8> = line
                .split_whitespace()
                .map(|token| token.parse::<u8>().expect("a whole number"))
                .collect();
            assert_eq!(channels.len(), 3, "the pixel line carries three channels");
        }
    }
}
