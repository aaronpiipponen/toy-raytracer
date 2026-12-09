//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Run the built binary with the arguments and capture its output.
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("run the binary")
}

/// Create a fresh scratch directory that the test removes when it finishes.
fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create the scratch directory");
    dir
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let dir = scratch_dir("png-match");
    let png_path = dir.join("match.png");
    let png_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        png_path.to_str().unwrap(),
    ]);
    assert!(
        png_output.status.success(),
        "the PNG render succeeds: {}",
        String::from_utf8_lossy(&png_output.stderr)
    );
    assert_eq!(
        crc32(b"IEND".iter().copied()),
        0xAE42_6082,
        "CRC-32 known vector"
    );
    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).unwrap());
    assert_eq!((width, height), (8, 4));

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
        ppm_path.to_str().unwrap(),
    ]);
    assert!(
        ppm_output.status.success(),
        "the PPM render succeeds: {}",
        String::from_utf8_lossy(&ppm_output.stderr)
    );
    let ppm_pixels = read_ppm(&fs::read(&ppm_path).unwrap());
    assert_eq!(ppm_pixels.len(), 8 * 4);

    for index in [0, 2 * 8 + 4, 8 * 4 - 1] {
        assert_eq!(
            png_pixels[index], ppm_pixels[index],
            "pixel {index} matches in both formats"
        );
    }

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let dir = scratch_dir("rejects");
    let output = dir.join("rejected.png");
    let output_arg = output.to_str().unwrap();
    let cases = [
        vec!["--nonsense", "--output", output_arg],
        vec!["--width", "wide", "--output", output_arg],
        vec!["--samples", "0", "--output", output_arg],
    ];
    for args in cases {
        let result = run(&args);
        assert!(!result.status.success(), "the run is rejected: {args:?}");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr
                .lines()
                .any(|line| line.starts_with("usage: toy-raytracer")),
            "the usage line is printed: {args:?}"
        );
        assert!(!output.exists(), "no image is written: {args:?}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let dir = scratch_dir("format");
    let png_path = dir.join("a.png");
    let result = run(&[
        "--width",
        "4",
        "--height",
        "2",
        "--samples",
        "1",
        "--output",
        png_path.to_str().unwrap(),
    ]);
    assert!(result.status.success());
    assert!(fs::read(&png_path)
        .unwrap()
        .starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a,]));

    let ppm_path = dir.join("a.ppm");
    let result = run(&[
        "--width",
        "4",
        "--height",
        "2",
        "--samples",
        "1",
        "--output",
        ppm_path.to_str().unwrap(),
    ]);
    assert!(result.status.success());
    assert!(fs::read(&ppm_path).unwrap().starts_with(b"P3"));

    let explicit_path = dir.join("b.png");
    let result = run(&[
        "--width",
        "4",
        "--height",
        "2",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        explicit_path.to_str().unwrap(),
    ]);
    assert!(result.status.success());
    assert!(fs::read(&explicit_path).unwrap().starts_with(b"P3"));

    let unknown_path = dir.join("a.jpg");
    let result = run(&[
        "--width",
        "4",
        "--height",
        "2",
        "--samples",
        "1",
        "--output",
        unknown_path.to_str().unwrap(),
    ]);
    assert!(!result.status.success());
    assert!(!unknown_path.exists());

    fs::remove_dir_all(&dir).unwrap();
}

/// Decode exactly the PNG the writer produces: chunk CRCs, one stored-block `IDAT`, filter 0.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        "PNG signature"
    );
    let mut position = 8;
    let mut width = 0;
    let mut height = 0;
    let mut idat_started = false;
    let mut idat_data = Vec::new();
    let mut saw_iend = false;
    while position < bytes.len() {
        let length = u32::from_be_bytes(bytes[position..position + 4].try_into().unwrap()) as usize;
        let kind = &bytes[position + 4..position + 8];
        let data = &bytes[position + 8..position + 8 + length];
        let crc = u32::from_be_bytes(
            bytes[position + 8 + length..position + 12 + length]
                .try_into()
                .unwrap(),
        );
        assert_eq!(
            crc,
            crc32(kind.iter().copied().chain(data.iter().copied())),
            "chunk CRC for {}",
            String::from_utf8_lossy(kind)
        );
        position += 12 + length;
        if kind == b"IHDR" {
            assert_eq!(length, 13);
            width = u32::from_be_bytes(data[0..4].try_into().unwrap());
            height = u32::from_be_bytes(data[4..8].try_into().unwrap());
            assert_eq!(data[8], 8, "bit depth");
            assert_eq!(data[9], 2, "colour type");
            assert_eq!(data[10], 0, "compression method");
            assert_eq!(data[11], 0, "filter method");
            assert_eq!(data[12], 0, "interlace method");
        } else if kind == b"IDAT" {
            assert!(!idat_started, "one IDAT chunk");
            idat_started = true;
            idat_data.extend_from_slice(data);
        } else if kind == b"IEND" {
            assert_eq!(length, 0);
            saw_iend = true;
        } else {
            panic!("unexpected chunk {}", String::from_utf8_lossy(kind));
        }
    }
    assert!(idat_started, "one IDAT chunk");
    assert!(saw_iend, "IEND chunk");
    decode_idat(&idat_data, width, height)
}

/// Decode a zlib stream of stored deflate blocks into RGB pixels.
fn decode_idat(data: &[u8], width: u32, height: u32) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(data[0] & 0x0f, 8, "deflate compression method");
    assert_eq!(data[1] & 0x20, 0, "no preset dictionary");
    assert_eq!(
        u16::from_be_bytes([data[0], data[1]]) % 31,
        0,
        "zlib header check bits"
    );
    let mut position = 2;
    let mut raw = Vec::new();
    loop {
        let header = data[position];
        position += 1;
        let last = header & 1 == 1;
        assert_eq!(header & 0b110, 0, "stored deflate block");
        let length = u16::from_le_bytes([data[position], data[position + 1]]) as usize;
        let complement = u16::from_le_bytes([data[position + 2], data[position + 3]]);
        assert_eq!(complement, !(length as u16), "block length complement");
        position += 4;
        raw.extend_from_slice(&data[position..position + length]);
        position += length;
        if last {
            break;
        }
    }
    let trailer = u32::from_be_bytes(data[position..position + 4].try_into().unwrap());
    assert_eq!(trailer, adler32(&raw), "Adler-32 trailer");
    assert_eq!(position + 4, data.len(), "one zlib stream");

    let stride = 3 * width as usize;
    assert_eq!(raw.len(), (stride + 1) * height as usize, "scanline bytes");
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for row in 0..height as usize {
        let start = row * (stride + 1);
        assert_eq!(raw[start], 0, "filter byte of row {row}");
        for column in 0..width as usize {
            let at = start + 1 + column * 3;
            pixels.push([raw[at], raw[at + 1], raw[at + 2]]);
        }
    }
    (width, height, pixels)
}

/// Read the ASCII P3 pixels of a PPM file.
fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).unwrap();
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"));
    let _width: usize = tokens.next().unwrap().parse().unwrap();
    let _height: usize = tokens.next().unwrap().parse().unwrap();
    assert_eq!(tokens.next(), Some("255"));
    let mut pixels = Vec::new();
    while let Some(red) = tokens.next() {
        let red: u8 = red.parse().unwrap();
        let green: u8 = tokens.next().unwrap().parse().unwrap();
        let blue: u8 = tokens.next().unwrap().parse().unwrap();
        pixels.push([red, green, blue]);
    }
    pixels
}

/// Return the reflected CRC-32 with polynomial `0xEDB8_8320`.
fn crc32(bytes: impl Iterator<Item = u8>) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    crc ^ 0xffff_ffff
}

/// Return the Adler-32 of the data with modulus 65521.
fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
