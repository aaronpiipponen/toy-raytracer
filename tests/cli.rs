//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// A temporary directory that removes itself when the test ends.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> ScratchDir {
    let path = std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    ScratchDir(path)
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .unwrap()
}

fn path_string(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Decode exactly the stored-block RGB PNG the writer produces.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(&bytes[..8], &PNG_SIGNATURE, "PNG signature");

    let mut position = 8;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut idat = None;
    let mut saw_iend = false;

    while position < bytes.len() {
        let length = u32::from_be_bytes(bytes[position..position + 4].try_into().unwrap()) as usize;
        let kind = &bytes[position + 4..position + 8];
        let data = &bytes[position + 8..position + 8 + length];
        let stored_crc = u32::from_be_bytes(
            bytes[position + 8 + length..position + 12 + length]
                .try_into()
                .unwrap(),
        );
        let mut checked = Vec::new();
        checked.extend_from_slice(kind);
        checked.extend_from_slice(data);
        assert_eq!(crc32(&checked), stored_crc, "chunk CRC-32");
        position += 12 + length;

        match kind {
            b"IHDR" => {
                assert_eq!(length, 13, "IHDR length");
                width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                assert_eq!(data[8], 8, "bit depth");
                assert_eq!(data[9], 2, "colour type");
                assert_eq!(data[10], 0, "compression");
                assert_eq!(data[11], 0, "filter");
                assert_eq!(data[12], 0, "interlace");
            }
            b"IDAT" => {
                assert!(idat.is_none(), "exactly one IDAT chunk");
                idat = Some(data.to_vec());
            }
            b"IEND" => {
                saw_iend = true;
                break;
            }
            _ => panic!("unexpected chunk {kind:?}"),
        }
    }
    assert!(saw_iend, "IEND chunk");

    let idat = idat.expect("an IDAT chunk");
    assert_eq!(&idat[..2], &[0x78, 0x01], "zlib header");

    let mut raw = Vec::new();
    let mut position = 2;
    loop {
        let header = idat[position];
        assert!(header == 0x00 || header == 0x01, "stored block header");
        let length = u16::from_le_bytes([idat[position + 1], idat[position + 2]]) as usize;
        let check = u16::from_le_bytes([idat[position + 3], idat[position + 4]]);
        assert_eq!(!(length as u16), check, "stored block length");
        let start = position + 5;
        raw.extend_from_slice(&idat[start..start + length]);
        position = start + length;
        if header == 0x01 {
            break;
        }
    }
    let stored_adler = u32::from_be_bytes(idat[position..position + 4].try_into().unwrap());
    assert_eq!(adler32(&raw), stored_adler, "zlib Adler-32");
    assert_eq!(position + 4, idat.len(), "zlib trailer ends the chunk");

    let stride = width as usize * 3;
    assert_eq!(raw.len(), height as usize * (stride + 1), "raw image size");
    let mut pixels = Vec::with_capacity(width as usize * height as usize);
    for row in 0..height as usize {
        let start = row * (stride + 1);
        assert_eq!(raw[start], 0, "scanline filter byte");
        for column in 0..width as usize {
            let at = start + 1 + column * 3;
            pixels.push([raw[at], raw[at + 1], raw[at + 2]]);
        }
    }
    (width, height, pixels)
}

/// Read a binary-free P3 PPM into row-major RGB triples.
fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).unwrap();
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"), "PPM magic");
    let width: usize = tokens.next().unwrap().parse().unwrap();
    let height: usize = tokens.next().unwrap().parse().unwrap();
    assert_eq!(tokens.next(), Some("255"), "PPM maximum");
    let mut pixels = Vec::with_capacity(width * height);
    for _ in 0..width * height {
        let red: u8 = tokens.next().unwrap().parse().unwrap();
        let green: u8 = tokens.next().unwrap().parse().unwrap();
        let blue: u8 = tokens.next().unwrap().parse().unwrap();
        pixels.push([red, green, blue]);
    }
    assert_eq!(tokens.next(), None, "PPM has no trailing tokens");
    pixels
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let dir = scratch("png-pixels");
    let png_path = dir.path().join("match.png");
    let ppm_path = dir.path().join("match.ppm");

    let png = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        path_string(&png_path),
    ]);
    assert!(png.status.success(), "PNG render failed");

    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).unwrap());
    assert_eq!((width, height), (8, 4), "PNG dimensions");

    let ppm = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        path_string(&ppm_path),
    ]);
    assert!(ppm.status.success(), "PPM render failed");
    let ppm_pixels = read_ppm(&fs::read(&ppm_path).unwrap());
    assert_eq!(ppm_pixels.len(), 32, "PPM pixel count");

    // Index 0 is sky, 11 a sphere pixel, 16 ground and 31 sky again.
    for index in [0, 11, 16, 31] {
        assert_eq!(
            png_pixels[index], ppm_pixels[index],
            "pixel {index} differs between PNG and PPM"
        );
    }
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let dir = scratch("rejected");
    let output = dir.path().join("rejected.png");

    let unknown = run(&["--nonsense", "--output", path_string(&output)]);
    let unparsable = run(&["--width", "wide", "--output", path_string(&output)]);
    let zero_samples = run(&["--samples", "0", "--output", path_string(&output)]);

    for result in [unknown, unparsable, zero_samples] {
        assert!(!result.status.success(), "the run exits non-zero");
        assert!(!result.stderr.is_empty(), "the run reports an error");
        assert!(!output.exists(), "no image is written");
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let dir = scratch("format");
    let png_path = dir.path().join("a.png");
    let ppm_path = dir.path().join("a.ppm");
    let explicit_path = dir.path().join("b.png");
    let rejected_path = dir.path().join("a.jpg");

    let png = run(&["--output", path_string(&png_path)]);
    assert!(png.status.success(), "png extension render failed");
    let png_bytes = fs::read(&png_path).unwrap();
    assert!(
        png_bytes.starts_with(&PNG_SIGNATURE),
        "png extension gives PNG"
    );

    let ppm = run(&["--output", path_string(&ppm_path)]);
    assert!(ppm.status.success(), "ppm extension render failed");
    let ppm_bytes = fs::read(&ppm_path).unwrap();
    assert!(ppm_bytes.starts_with(b"P3"), "ppm extension gives PPM");

    let explicit = run(&["--format", "ppm", "--output", path_string(&explicit_path)]);
    assert!(explicit.status.success(), "explicit format render failed");
    let explicit_bytes = fs::read(&explicit_path).unwrap();
    assert!(
        explicit_bytes.starts_with(b"P3"),
        "an explicit --format wins over the extension"
    );

    let rejected = run(&["--output", path_string(&rejected_path)]);
    assert!(!rejected.status.success(), "a .jpg output exits non-zero");
    assert!(!rejected_path.exists(), "no .jpg image is written");
}
