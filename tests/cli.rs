//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// Run the binary with the arguments and capture its output.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("the toy-raytracer binary runs")
}

/// A temporary directory that is removed when the test ends.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("the scratch directory is created");
        ScratchDir(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let dir = ScratchDir::new("match");
    let png_path = dir.join("match.png");
    let png_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        png_path.to_str().expect("the PNG path is UTF-8"),
    ]);
    assert!(
        png_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&png_output.stderr)
    );

    let ppm_path = dir.join("match.ppm");
    let ppm_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        ppm_path.to_str().expect("the PPM path is UTF-8"),
    ]);
    assert!(
        ppm_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ppm_output.stderr)
    );

    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).expect("the PNG exists"));
    assert_eq!((width, height), (8, 4));
    let ppm_pixels = read_ppm(&fs::read_to_string(&ppm_path).expect("the PPM exists"));
    assert_eq!(png_pixels.len(), ppm_pixels.len());
    for index in [0, (4 / 2) * 8 + 8 / 2, 8 * 4 - 1] {
        assert_eq!(png_pixels[index], ppm_pixels[index], "pixel {index}");
    }
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let dir = ScratchDir::new("rejected");
    let output = dir.join("rejected.png");
    let output = output.to_str().expect("the output path is UTF-8");
    let cases: [&[&str]; 3] = [
        &["--nonsense", "--output", output],
        &["--width", "wide", "--output", output],
        &["--samples", "0", "--output", output],
    ];
    for args in cases {
        let result = run(args);
        assert!(!result.status.success(), "{args:?} exits non-zero");
        assert!(
            !result.stderr.is_empty(),
            "{args:?} prints to standard error"
        );
        assert!(!Path::new(output).exists(), "{args:?} writes no file");
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let dir = ScratchDir::new("format");
    let png = dir.join("a.png");
    let ppm = dir.join("a.ppm");
    let forced = dir.join("b.png");
    let unknown = dir.join("a.jpg");

    let png_args = [
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        png.to_str().unwrap(),
    ];
    assert!(run(&png_args).status.success());
    assert!(fs::read(&png)
        .expect("the PNG exists")
        .starts_with(&PNG_SIGNATURE));

    let ppm_args = [
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        ppm.to_str().unwrap(),
    ];
    assert!(run(&ppm_args).status.success());
    assert!(fs::read(&ppm).expect("the PPM exists").starts_with(b"P3"));

    let forced_args = [
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        forced.to_str().unwrap(),
    ];
    assert!(run(&forced_args).status.success());
    assert!(fs::read(&forced)
        .expect("the forced file exists")
        .starts_with(b"P3"));

    let rejected = run(&["--output", unknown.to_str().unwrap()]);
    assert!(!rejected.status.success());
    assert!(!unknown.exists());
}

/// Decode the PNG this writer produces into its width, height and RGB pixels.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(&bytes[..8], &PNG_SIGNATURE, "PNG signature");
    let mut position = 8;
    let mut width = None;
    let mut height = None;
    let mut data = Vec::new();
    let mut data_chunks = 0;
    loop {
        let length = read_u32(&bytes[position..position + 4]) as usize;
        let kind = &bytes[position + 4..position + 8];
        let data_start = position + 8;
        let data_end = data_start + length;
        let chunk = &bytes[data_start..data_end];
        let stored_crc = read_u32(&bytes[data_end..data_end + 4]);
        assert_eq!(
            stored_crc,
            crc32(&bytes[position + 4..data_end]),
            "CRC of chunk {}",
            String::from_utf8_lossy(kind)
        );
        match kind {
            b"IHDR" => {
                assert_eq!(length, 13, "IHDR length");
                width = Some(read_u32(&chunk[0..4]));
                height = Some(read_u32(&chunk[4..8]));
                assert_eq!(chunk[8], 8, "bit depth");
                assert_eq!(chunk[9], 2, "colour type");
                assert_eq!(chunk[10], 0, "compression method");
                assert_eq!(chunk[11], 0, "filter method");
                assert_eq!(chunk[12], 0, "interlace method");
            }
            b"IDAT" => {
                data_chunks += 1;
                data.extend_from_slice(chunk);
            }
            b"IEND" => {
                assert!(chunk.is_empty(), "IEND has no data");
                break;
            }
            other => panic!("unexpected chunk {}", String::from_utf8_lossy(other)),
        }
        position = data_end + 4;
    }
    assert_eq!(data_chunks, 1, "one IDAT chunk");
    let (width, height) = (
        width.expect("IHDR is present"),
        height.expect("IHDR is present"),
    );

    assert_eq!(&data[..2], &[0x78, 0x01], "zlib header");
    let mut position = 2;
    let mut raw = Vec::new();
    loop {
        let final_block = match data[position] {
            0x00 => false,
            0x01 => true,
            other => panic!("unexpected deflate block header {other:#04x}"),
        };
        position += 1;
        let length = u16::from_le_bytes(data[position..position + 2].try_into().unwrap()) as usize;
        let complement = u16::from_le_bytes(data[position + 2..position + 4].try_into().unwrap());
        position += 4;
        assert_eq!(
            complement,
            !(length as u16),
            "stored block length complement"
        );
        raw.extend_from_slice(&data[position..position + length]);
        position += length;
        if final_block {
            break;
        }
    }
    let stored_adler = read_u32(&data[position..position + 4]);
    position += 4;
    assert_eq!(position, data.len(), "the zlib stream fills the IDAT chunk");
    assert_eq!(stored_adler, adler32(&raw), "Adler-32 trailer");

    let row_length = 1 + 3 * width as usize;
    assert_eq!(
        raw.len(),
        height as usize * row_length,
        "raw scanline length"
    );
    let mut pixels = Vec::with_capacity(width as usize * height as usize);
    for row in 0..height as usize {
        let start = row * row_length;
        assert_eq!(raw[start], 0, "filter byte of row {row}");
        for column in 0..width as usize {
            let offset = start + 1 + 3 * column;
            pixels.push([raw[offset], raw[offset + 1], raw[offset + 2]]);
        }
    }
    (width, height, pixels)
}

/// Read the RGB triples of a P3 image.
fn read_ppm(text: &str) -> Vec<[u8; 3]> {
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"));
    tokens.next().expect("the width is present");
    tokens.next().expect("the height is present");
    assert_eq!(tokens.next(), Some("255"));
    tokens
        .map(|token| token.parse::<u8>().expect("a channel in 0..=255"))
        .collect::<Vec<_>>()
        .chunks_exact(3)
        .map(|channel| [channel[0], channel[1], channel[2]])
        .collect()
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes.try_into().expect("four bytes"))
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= u32::from(*byte);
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
    for byte in data {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
