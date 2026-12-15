//! Render a fixed scene and write it to standard output as a PPM image.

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

use std::io::{self, Write};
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

const SEED: u64 = 42;
const USAGE: &str =
    "usage: toy-raytracer [--width N] [--height N] [--samples N] [--output PATH] [--format png|ppm]";

/// The output image format.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Format {
    Png,
    Ppm,
}

/// The resolved command-line settings.
struct Settings {
    width: usize,
    height: usize,
    samples: usize,
    output: PathBuf,
    format: Format,
}

fn parse_settings(args: &[String]) -> Result<Settings, String> {
    let mut width = 400usize;
    let mut height = 200usize;
    let mut samples = 16usize;
    let mut output = PathBuf::from("render.png");
    let mut format: Option<Format> = None;
    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        if !matches!(
            option,
            "--width" | "--height" | "--samples" | "--output" | "--format"
        ) {
            return Err(format!("unknown option {option}\n{USAGE}"));
        }
        let Some(value) = args.get(index + 1) else {
            return Err(format!("missing value for {option}\n{USAGE}"));
        };
        match option {
            "--width" => width = parse_positive(value, "--width")?,
            "--height" => height = parse_positive(value, "--height")?,
            "--samples" => samples = parse_positive(value, "--samples")?,
            "--output" => output = PathBuf::from(value),
            "--format" => {
                format = Some(match value.as_str() {
                    "png" => Format::Png,
                    "ppm" => Format::Ppm,
                    _ => return Err(format!("unknown format {value}\n{USAGE}")),
                });
            }
            _ => unreachable!(),
        }
        index += 2;
    }
    if width < 2 || height < 2 {
        return Err(format!("width and height must be at least 2\n{USAGE}"));
    }
    if samples < 1 {
        return Err(format!("samples must be at least 1\n{USAGE}"));
    }
    let resolved_format = match format {
        Some(format) => format,
        None => match output
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("png") => Format::Png,
            Some("ppm") => Format::Ppm,
            _ => {
                return Err(format!(
                    "output extension must be .png or .ppm, or pass --format\n{USAGE}"
                ));
            }
        },
    };
    Ok(Settings {
        width,
        height,
        samples,
        output,
        format: resolved_format,
    })
}

fn parse_positive(value: &str, option: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .map_err(|_| format!("bad value {value} for {option}\n{USAGE}"))
}

/// The sky gradient seen along a ray that misses every object.
fn background(ray: &Ray) -> Colour {
    let t = 0.5 * (ray.direction.unit().y + 1.0);
    Vec3::new(1.0, 1.0, 1.0) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

/// The colour along a ray, following scattered rays for up to 50 bounces.
fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour {
    let mut throughput = Vec3::new(1.0, 1.0, 1.0);
    let mut current = *ray;
    for _ in 0..50 {
        let Some(hit) = world.hit(&current, 0.001, f64::INFINITY) else {
            return throughput * background(&current);
        };
        debug_assert!((0.0..=1.0).contains(&hit.u) && (0.0..=1.0).contains(&hit.v));
        let Some((attenuation, scattered)) = hit.material.scatter(&current, &hit, rng) else {
            return Vec3::new(0.0, 0.0, 0.0);
        };
        throughput = throughput * attenuation;
        current = scattered;
    }
    Vec3::new(0.0, 0.0, 0.0)
}

fn scene() -> HittableList {
    let mut world = HittableList::default();
    world.add(Box::new(Sphere::new(
        Vec3::new(0.0, 0.0, -1.0),
        0.5,
        Rc::new(Lambertian::new(Colour::new(0.7, 0.3, 0.2))),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(0.0, -100.5, -1.0),
        100.0,
        Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(1.0, -0.25, -1.0),
        0.25,
        Rc::new(Metal::new(Colour::new(0.8, 0.8, 0.85), 0.1)),
    )));
    world.add(Box::new(Sphere::new(
        Vec3::new(-1.0, -0.25, -1.0),
        0.25,
        Rc::new(Dielectric::new(1.5)),
    )));
    world.add(Box::new(Triangle::new(
        Vec3::new(-2.2, 0.6, -2.0),
        Vec3::new(-1.5, 0.6, -2.0),
        Vec3::new(-1.85, 1.3, -2.0),
        Rc::new(Lambertian::new(Colour::new(0.2, 0.6, 0.7))),
    )));
    world.add(Box::new(Plane::new(
        Vec3::new(0.0, -0.5, -1.0),
        Vec3::new(0.0, 1.0, 0.0),
        Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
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
        let percent = (height - row) * 100 / height;
        let _ = write!(io::stderr(), "\rRendering: {percent}%");
        let _ = io::stderr().flush();
    }
    let _ = writeln!(io::stderr());
    pixels
}

pub(crate) fn to_byte(channel: f64) -> u8 {
    let corrected = channel.clamp(0.0, 1.0).sqrt();
    (255.999 * corrected) as u8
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let settings = match parse_settings(&args) {
        Ok(settings) => settings,
        Err(message) => {
            eprintln!("error: {message}");
            std::process::exit(2);
        }
    };
    let pixels = render(settings.width, settings.height, settings.samples);
    let mut out = match std::fs::File::create(&settings.output) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("error: cannot write {}: {error}", settings.output.display());
            std::process::exit(1);
        }
    };
    let result = match settings.format {
        Format::Png => png::write_png(&mut out, settings.width, settings.height, &pixels),
        Format::Ppm => write_ppm(&mut out, settings.width, settings.height, &pixels),
    };
    if let Err(error) = result {
        eprintln!("error: cannot write {}: {error}", settings.output.display());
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

    #[test]
    fn rendering_the_same_options_gives_the_same_colours() {
        assert_eq!(render(10, 5, 2), render(10, 5, 2));
    }

    #[test]
    fn the_default_settings_match_the_documented_defaults() {
        let settings = parse_settings(&[]).expect("the defaults parse");
        assert_eq!(settings.width, 400);
        assert_eq!(settings.height, 200);
        assert_eq!(settings.samples, 16);
        assert_eq!(settings.output, PathBuf::from("render.png"));
        assert_eq!(settings.format, Format::Png);
    }

    #[test]
    fn an_explicit_format_wins_over_the_output_extension() {
        let args: Vec<String> = ["--output", "image.ppm", "--format", "png"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let settings = parse_settings(&args).expect("the settings parse");
        assert_eq!(settings.format, Format::Png);
    }

    #[test]
    fn a_repeated_option_keeps_its_last_value() {
        let args: Vec<String> = ["--width", "10", "--width", "20"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(parse_settings(&args).expect("parses").width, 20);
    }
}
