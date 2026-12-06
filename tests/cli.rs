//! Run the built binary and check its command line and image output.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A scratch path removed when the test ends.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "toy-raytracer-{}-{}-{name}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_file(&path);
        Scratch { path }
    }

    fn as_str(&self) -> &str {
        self.path.to_str().expect("the scratch path is UTF-8")
    }

    fn bytes(&self) -> Vec<u8> {
        fs::read(&self.path).expect("the output file exists")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn run_render(output: &Scratch, extra: &[&str]) -> Output {
    let mut arguments = vec![
        "--width",
        "16",
        "--height",
        "8",
        "--samples",
        "2",
        "--output",
        output.as_str(),
    ];
    arguments.extend_from_slice(extra);
    run(&arguments)
}

/// The RGB bytes of a P3 PPM file, row by row from the top.
fn ppm_pixels(bytes: &[u8]) -> (usize, usize, Vec<u8>) {
    let text = String::from_utf8(bytes.to_vec()).expect("the PPM is text");
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"));
    let width: usize = tokens.next().expect("width").parse().expect("a width");
    let height: usize = tokens.next().expect("height").parse().expect("a height");
    let depth: usize = tokens.next().expect("depth").parse().expect("a depth");
    assert_eq!(depth, 255);
    let pixels = tokens
        .map(|token| token.parse::<u8>().expect("a channel"))
        .collect();
    (width, height, pixels)
}

/// The RGB bytes of the PNG this program writes, row by row from the top, without filter bytes.
fn png_pixels(bytes: &[u8]) -> (usize, usize, Vec<u8>) {
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );
    let mut width = 0;
    let mut height = 0;
    let mut stream = Vec::new();
    let mut position = 8;
    while position < bytes.len() {
        let length = u32::from_be_bytes(bytes[position..position + 4].try_into().unwrap()) as usize;
        let kind = &bytes[position + 4..position + 8];
        let data = &bytes[position + 8..position + 8 + length];
        match kind {
            b"IHDR" => {
                width = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
                height = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
                assert_eq!(&data[8..13], &[8, 2, 0, 0, 0]);
            }
            b"IDAT" => stream.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
        position += 12 + length;
    }
    assert_eq!(&stream[..2], &[0x78, 0x01]);
    let mut raw = Vec::new();
    let mut position = 2;
    loop {
        let header = stream[position];
        let length =
            u16::from_le_bytes(stream[position + 1..position + 3].try_into().unwrap()) as usize;
        let complement = u16::from_le_bytes(stream[position + 3..position + 5].try_into().unwrap());
        assert_eq!(complement, !(length as u16));
        raw.extend_from_slice(&stream[position + 5..position + 5 + length]);
        position += 5 + length;
        if header & 1 == 1 {
            break;
        }
    }
    let stride = width * 3;
    let mut pixels = Vec::with_capacity(width * height * 3);
    for row in 0..height {
        let start = row * (stride + 1);
        assert_eq!(raw[start], 0, "the row uses no filter");
        pixels.extend_from_slice(&raw[start + 1..start + 1 + stride]);
    }
    (width, height, pixels)
}

fn pixel(pixels: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let start = (y * width + x) * 3;
    [pixels[start], pixels[start + 1], pixels[start + 2]]
}

#[test]
fn a_png_matches_the_ppm_rendering_of_the_same_scene() {
    let png = Scratch::new("scene.png");
    let ppm = Scratch::new("scene.ppm");
    let png_run = run_render(&png, &["--format", "png"]);
    let ppm_run = run_render(&ppm, &["--format", "ppm"]);
    assert!(png_run.status.success());
    assert!(ppm_run.status.success());
    assert!(png_run.stdout.is_empty(), "standard output stays empty");
    assert!(!png_run.stderr.is_empty(), "a progress line is reported");

    let (png_width, png_height, png_pixels) = png_pixels(&png.bytes());
    let (ppm_width, ppm_height, ppm_pixels) = ppm_pixels(&ppm.bytes());
    assert_eq!((png_width, png_height), (16, 8));
    assert_eq!((ppm_width, ppm_height), (16, 8));
    for (x, y) in [(0, 0), (7, 4), (15, 7), (4, 2)] {
        assert_eq!(
            pixel(&png_pixels, png_width, x, y),
            pixel(&ppm_pixels, ppm_width, x, y),
            "pixel ({x}, {y})"
        );
    }
}

#[test]
fn the_same_options_produce_the_same_bytes() {
    let first = Scratch::new("first.png");
    let second = Scratch::new("second.png");
    assert!(run_render(&first, &[]).status.success());
    assert!(run_render(&second, &[]).status.success());
    assert_eq!(first.bytes(), second.bytes());
}

#[test]
fn a_bad_option_exits_with_status_two_and_writes_nothing() {
    let output = Scratch::new("bad.ppm");
    let run = run(&["--bogus", "value", "--output", output.as_str()]);
    assert_eq!(run.status.code(), Some(2));
    assert!(!run.stderr.is_empty());
    assert!(!output.path.exists());
}

#[test]
fn a_bad_value_exits_with_status_two_and_writes_nothing() {
    let output = Scratch::new("bad.ppm");
    let run = run(&["--width", "not-a-number", "--output", output.as_str()]);
    assert_eq!(run.status.code(), Some(2));
    assert!(!run.stderr.is_empty());
    assert!(!output.path.exists());
}

#[test]
fn an_unknown_format_exits_with_status_two_and_writes_nothing() {
    let output = Scratch::new("bad.ppm");
    let run = run(&["--format", "gif", "--output", output.as_str()]);
    assert_eq!(run.status.code(), Some(2));
    assert!(!run.stderr.is_empty());
    assert!(!output.path.exists());
}

#[test]
fn the_extension_selects_the_format_and_an_explicit_format_wins() {
    let png = Scratch::new("extension.png");
    let ppm = Scratch::new("extension.ppm");
    assert!(run_render(&png, &[]).status.success());
    assert_eq!(
        &png.bytes()[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );
    assert!(run_render(&ppm, &[]).status.success());
    assert!(ppm.bytes().starts_with(b"P3"));

    let overridden = Scratch::new("overridden.ppm");
    assert!(run_render(&overridden, &["--format", "png"])
        .status
        .success());
    assert_eq!(
        &overridden.bytes()[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );

    let unknown = Scratch::new("unknown.xyz");
    let run = run_render(&unknown, &[]);
    assert_eq!(run.status.code(), Some(2));
    assert!(!unknown.path.exists());
    assert!(run_render(&unknown, &["--format", "ppm"]).status.success());
    assert!(unknown.bytes().starts_with(b"P3"));
}
