//! Render a fixed scene and write it to a file as a PNG or PPM image.

mod aabb;
mod camera;
mod hittable;
mod material;
// The fixed scene contains no plane.
#[allow(dead_code)]
mod plane;
mod png;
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

/// The sky gradient along a ray that hits nothing.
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
        Vec3::new(-1.1, 0.0, -1.0),
        0.5,
        Rc::new(Dielectric::new(1.5)),
    )));
    world.add(Box::new(Triangle::new(
        Vec3::new(-1.2, 1.2, -2.0),
        Vec3::new(1.2, 1.2, -2.0),
        Vec3::new(0.0, 2.0, -2.0),
        Rc::new(Lambertian::new(Colour::new(0.6, 0.6, 0.6))),
    )));
    world
}

/// Render every pixel's colour, row by row from the top, each averaging `samples` jittered rays,
/// reporting each finished row to `progress`.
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
    let mut rows_done = 0usize;
    for row in (0..height).rev() {
        for column in 0..width {
            let mut colour = Colour::new(0.0, 0.0, 0.0);
            for _ in 0..samples {
                let u = (column as f64 + rng.next_f64() - 0.5) / (width - 1) as f64;
                let v = (row as f64 + rng.next_f64() - 0.5) / (height - 1) as f64;
                colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
            }
            pixels.push(colour / samples as f64);
        }
        rows_done += 1;
        write!(progress, "\r{rows_done}/{height}")?;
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

/// Resolve the command-line arguments into one set of settings.
fn parse_args(args: &[String]) -> Result<Settings, String> {
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut samples = DEFAULT_SAMPLES;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut explicit_format = None;

    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        let value = args.get(index + 1).map(String::as_str);
        match option {
            "--width" => {
                let value = value.ok_or_else(|| format!("missing value for {option}"))?;
                width = parse_at_least(value, 2, option)?;
            }
            "--height" => {
                let value = value.ok_or_else(|| format!("missing value for {option}"))?;
                height = parse_at_least(value, 2, option)?;
            }
            "--samples" => {
                let value = value.ok_or_else(|| format!("missing value for {option}"))?;
                samples = parse_at_least(value, 1, option)?;
            }
            "--output" => {
                let value = value.ok_or_else(|| format!("missing value for {option}"))?;
                output = PathBuf::from(value);
            }
            "--format" => {
                let value = value.ok_or_else(|| format!("missing value for {option}"))?;
                explicit_format = Some(match value {
                    "png" => Format::Png,
                    "ppm" => Format::Ppm,
                    other => return Err(format!("unrecognised format: {other}")),
                });
            }
            other => return Err(format!("unknown argument: {other}")),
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

/// Parse a numeric option value that must be at least `minimum`.
fn parse_at_least(value: &str, minimum: usize, option: &str) -> Result<usize, String> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| format!("invalid value for {option}: {value}"))?;
    if parsed < minimum {
        return Err(format!("{option} must be at least {minimum}"));
    }
    Ok(parsed)
}

/// Choose the output format: an explicit format wins, otherwise the output extension decides.
fn resolve_format(explicit: Option<Format>, output: &Path) -> Result<Format, String> {
    if let Some(format) = explicit {
        return Ok(format);
    }
    match output.extension().and_then(|extension| extension.to_str()) {
        Some("png") => Ok(Format::Png),
        Some("ppm") => Ok(Format::Ppm),
        _ => Err(format!("cannot choose a format from {}", output.display())),
    }
}

/// Render the scene once and write exactly one image file in the resolved format.
fn run(settings: &Settings) -> io::Result<()> {
    let mut progress = io::stderr();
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
    let args = std::env::args().skip(1).collect::<Vec<String>>();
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
    fn the_same_options_render_the_same_pixels() {
        assert_eq!(
            render(8, 4, 4, &mut io::sink()).expect("render succeeds"),
            render(8, 4, 4, &mut io::sink()).expect("render succeeds")
        );
    }

    #[test]
    fn more_samples_change_the_pixels() {
        let one = render(8, 4, 1, &mut io::sink()).expect("render succeeds");
        let many = render(8, 4, 16, &mut io::sink()).expect("render succeeds");
        assert!(
            one.iter().zip(&many).any(|(a, b)| a != b),
            "jittered samples change the pixels"
        );
    }

    #[test]
    fn the_center_pixel_shows_the_red_sphere() {
        let pixels = render(200, 100, 16, &mut io::sink()).expect("render succeeds");
        let center = pixels[(100 / 2) * 200 + 200 / 2];
        assert!(
            center.x > center.z,
            "the diffuse centre sphere is red-brown: {center:?}"
        );
    }

    #[test]
    fn the_top_row_is_sky() {
        let pixels = render(200, 100, 16, &mut io::sink()).expect("render succeeds");
        assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
    }

    #[test]
    fn the_triangle_is_rendered_above_the_sphere() {
        let pixels = render(200, 100, 16, &mut io::sink()).expect("render succeeds");
        let triangle = pixels[10 * 200 + 100];
        let sky = pixels[10 * 200 + 2];
        assert_ne!(triangle, sky, "the triangle hides the sky at its centre");
    }
}
