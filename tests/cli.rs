//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("run the binary")
}

struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch { dir }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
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
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        "PNG signature"
    );
    let mut offset = 8;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut idat: Vec<u8> = Vec::new();
    let mut idat_count = 0;
    while offset < bytes.len() {
        let len = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = &bytes[offset + 4..offset + 8];
        let data = &bytes[offset + 8..offset + 8 + len];
        let stored_crc = u32::from_be_bytes(
            bytes[offset + 8 + len..offset + 12 + len]
                .try_into()
                .unwrap(),
        );
        let mut crc_input = Vec::with_capacity(4 + len);
        crc_input.extend_from_slice(kind);
        crc_input.extend_from_slice(data);
        assert_eq!(crc32(&crc_input), stored_crc, "chunk CRC");
        match kind {
            b"IHDR" => {
                width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                assert_eq!(data[8], 8, "bit depth");
                assert_eq!(data[9], 2, "colour type");
                assert_eq!(data[12], 0, "interlace");
                assert_eq!(&data[10..12], &[0, 0], "compression and filter method");
            }
            b"IDAT" => {
                idat_count += 1;
                idat.extend_from_slice(data);
            }
            b"IEND" => assert_eq!(len, 0, "IEND data"),
            other => panic!("unexpected chunk {}", String::from_utf8_lossy(other)),
        }
        offset += 12 + len;
    }
    assert_eq!(idat_count, 1, "one IDAT chunk");
    assert_eq!(&idat[..2], &[0x78, 0x01], "zlib header");

    let mut pos = 2;
    let mut raw: Vec<u8> = Vec::new();
    loop {
        let header = idat[pos];
        let len = u16::from_le_bytes(idat[pos + 1..pos + 3].try_into().unwrap());
        let nlen = u16::from_le_bytes(idat[pos + 3..pos + 5].try_into().unwrap());
        assert_eq!(nlen, !len, "stored block complement");
        pos += 5;
        raw.extend_from_slice(&idat[pos..pos + len as usize]);
        pos += len as usize;
        if header == 0x01 {
            break;
        }
        assert_eq!(header, 0x00, "stored block header byte");
    }
    let trailer = u32::from_be_bytes(idat[pos..pos + 4].try_into().unwrap());
    assert_eq!(trailer, adler32(&raw), "Adler-32 trailer");
    assert_eq!(pos + 4, idat.len(), "no trailing IDAT bytes");

    let stride = 1 + 3 * width as usize;
    assert_eq!(raw.len(), stride * height as usize, "raw scanline size");
    let mut pixels = Vec::new();
    for row in 0..height as usize {
        let start = row * stride;
        assert_eq!(raw[start], 0, "filter byte");
        for column in 0..width as usize {
            let at = start + 1 + 3 * column;
            pixels.push([raw[at], raw[at + 1], raw[at + 2]]);
        }
    }
    (width, height, pixels)
}

fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).expect("PPM is text");
    let mut numbers = text.split_whitespace();
    assert_eq!(numbers.next(), Some("P3"));
    let width: usize = numbers.next().unwrap().parse().unwrap();
    let height: usize = numbers.next().unwrap().parse().unwrap();
    assert_eq!(numbers.next(), Some("255"));
    let mut pixels = Vec::with_capacity(width * height);
    for _ in 0..width * height {
        let r: u8 = numbers.next().unwrap().parse().unwrap();
        let g: u8 = numbers.next().unwrap().parse().unwrap();
        let b: u8 = numbers.next().unwrap().parse().unwrap();
        pixels.push([r, g, b]);
    }
    assert!(numbers.next().is_none(), "no extra PPM values");
    pixels
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let scratch = Scratch::new("match");
    let png_path = scratch.path("match.png");
    let ppm_path = scratch.path("match.ppm");

    let output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        png_path.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "PNG run succeeds");

    let output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        ppm_path.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "PPM run succeeds");

    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).unwrap());
    assert_eq!((width, height), (8, 4));
    let ppm_pixels = read_ppm(&fs::read(&ppm_path).unwrap());

    for index in [0usize, 8 * 2 + 4, 8 * 4 - 1] {
        assert_eq!(png_pixels[index], ppm_pixels[index], "pixel {index}");
    }
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let scratch = Scratch::new("rejected");
    let rejected = scratch.path("rejected.png");
    let rejected_str = rejected.to_str().unwrap();

    for args in [
        vec!["--nonsense", "--output", rejected_str],
        vec!["--width", "wide", "--output", rejected_str],
        vec!["--samples", "0", "--output", rejected_str],
    ] {
        let output = run(&args);
        assert!(!output.status.success(), "run with {args:?} fails");
        assert!(
            !output.stderr.is_empty(),
            "run with {args:?} reports an error"
        );
        assert!(
            !rejected.exists(),
            "failed run with {args:?} writes no file"
        );
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let scratch = Scratch::new("selects");
    let png_path = scratch.path("a.png");
    let ppm_path = scratch.path("a.ppm");
    let explicit_path = scratch.path("b.png");
    let jpg_path = scratch.path("a.jpg");

    let output = run(&["--output", png_path.to_str().unwrap()]);
    assert!(output.status.success(), "PNG default-size run succeeds");
    assert_eq!(
        &fs::read(&png_path).unwrap()[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        "PNG bytes"
    );

    let output = run(&["--output", ppm_path.to_str().unwrap()]);
    assert!(output.status.success(), "PPM extension run succeeds");
    assert!(fs::read(&ppm_path).unwrap().starts_with(b"P3"), "PPM bytes");

    let output = run(&[
        "--format",
        "ppm",
        "--output",
        explicit_path.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "explicit PPM run succeeds");
    assert!(
        fs::read(&explicit_path).unwrap().starts_with(b"P3"),
        "explicit format wins"
    );

    let output = run(&["--output", jpg_path.to_str().unwrap()]);
    assert!(!output.status.success(), "unknown extension fails");
    assert!(!jpg_path.exists(), "unknown extension writes no file");
}
