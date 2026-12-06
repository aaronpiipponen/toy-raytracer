//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::path::PathBuf;
use std::process::Command;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create the scratch directory");
        ScratchDir { path }
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("run the binary")
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let dir = ScratchDir::new("match");
    let png_path = dir.path.join("match.png");
    let png_run = run(&[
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
        png_run.status.success(),
        "png run failed: {}",
        stderr(&png_run)
    );
    let png_bytes = std::fs::read(&png_path).expect("read the png");
    let (width, height, png_pixels) = decode_png(&png_bytes);
    assert_eq!((width, height), (8, 4));

    let ppm_path = dir.path.join("match.ppm");
    let ppm_run = run(&[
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
        ppm_run.status.success(),
        "ppm run failed: {}",
        stderr(&ppm_run)
    );
    let ppm_pixels = read_ppm(&std::fs::read(&ppm_path).expect("read the ppm"));

    assert_eq!(png_pixels.len(), ppm_pixels.len());
    for index in [0, (4 / 2) * 8 + 8 / 2, 8 * 4 - 1] {
        assert_eq!(png_pixels[index], ppm_pixels[index], "pixel {index}");
    }
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let dir = ScratchDir::new("rejected");
    let output = dir.path.join("rejected.png");
    let output = output.to_str().unwrap();
    let cases: [&[&str]; 3] = [
        &["--nonsense", "--output", output],
        &["--width", "wide", "--output", output],
        &["--samples", "0", "--output", output],
    ];
    for args in cases {
        let result = run(args);
        assert!(!result.status.success(), "accepted {args:?}");
        assert!(!result.stderr.is_empty(), "no error printed for {args:?}");
        assert!(!PathBuf::from(output).exists(), "wrote a file for {args:?}");
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let dir = ScratchDir::new("formats");

    let png_path = dir.path.join("a.png");
    let png_run = run(&[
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
        png_run.status.success(),
        "png run failed: {}",
        stderr(&png_run)
    );
    let png_bytes = std::fs::read(&png_path).expect("read the png");
    assert_eq!(&png_bytes[..8], &PNG_SIGNATURE);

    let ppm_path = dir.path.join("a.ppm");
    let ppm_run = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        ppm_path.to_str().unwrap(),
    ]);
    assert!(
        ppm_run.status.success(),
        "ppm run failed: {}",
        stderr(&ppm_run)
    );
    let ppm_bytes = std::fs::read(&ppm_path).expect("read the ppm");
    assert!(ppm_bytes.starts_with(b"P3"));

    let explicit_path = dir.path.join("b.png");
    let explicit_run = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        explicit_path.to_str().unwrap(),
    ]);
    assert!(
        explicit_run.status.success(),
        "explicit format run failed: {}",
        stderr(&explicit_run)
    );
    let explicit_bytes = std::fs::read(&explicit_path).expect("read the explicit ppm");
    assert!(explicit_bytes.starts_with(b"P3"));

    let jpg_path = dir.path.join("a.jpg");
    let jpg_run = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        jpg_path.to_str().unwrap(),
    ]);
    assert!(!jpg_run.status.success(), "accepted an unknown extension");
    assert!(!jpg_path.exists(), "wrote a file for an unknown extension");
}

#[test]
fn reports_row_progress_on_standard_error_only() {
    let dir = ScratchDir::new("progress");
    let output = dir.path.join("progress.png");
    let result = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        output.to_str().unwrap(),
    ]);
    assert!(
        result.status.success(),
        "render failed: {}",
        stderr(&result)
    );
    assert!(result.stdout.is_empty(), "wrote to standard output");
    let progress = stderr(&result);
    assert!(!progress.trim().is_empty(), "printed no progress");
    assert!(
        progress.ends_with('\n'),
        "left the progress line unterminated"
    );
    assert_eq!(
        progress.matches('\n').count(),
        1,
        "printed more than one line"
    );
}

fn u16_le(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}

fn u32_from(bytes: &[u8]) -> u32 {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn crc32(kind: &[u8], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in kind.iter().chain(data.iter()) {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 == 1 {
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
        a = (a + byte as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

/// Decode the writer's own PNG output: one IDAT of stored blocks and filter bytes of zero.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(&bytes[..8], &PNG_SIGNATURE, "png signature");
    let (mut width, mut height) = (0u32, 0u32);
    let mut idat = Vec::new();
    let mut idat_chunks = 0;
    let mut saw_iend = false;
    let mut position = 8;
    while position < bytes.len() {
        let length = u32_from(&bytes[position..]) as usize;
        let kind = &bytes[position + 4..position + 8];
        let data = &bytes[position + 8..position + 8 + length];
        let stored_crc = u32_from(&bytes[position + 8 + length..]);
        assert_eq!(
            crc32(kind, data),
            stored_crc,
            "crc of chunk {}",
            String::from_utf8_lossy(kind)
        );
        match kind {
            b"IHDR" => {
                assert_eq!(data.len(), 13, "IHDR length");
                width = u32_from(data);
                height = u32_from(&data[4..]);
                assert_eq!(data[8], 8, "bit depth");
                assert_eq!(data[9], 2, "colour type");
                assert_eq!(data[10], 0, "compression");
                assert_eq!(data[11], 0, "filter");
                assert_eq!(data[12], 0, "interlace");
            }
            b"IDAT" => {
                idat_chunks += 1;
                idat.extend_from_slice(data);
            }
            b"IEND" => saw_iend = true,
            _ => {}
        }
        position += 12 + length;
    }
    assert!(saw_iend, "IEND chunk");
    assert_eq!(idat_chunks, 1, "one IDAT chunk");

    assert_eq!(&idat[..2], &[0x78, 0x01], "zlib header");
    let mut start = 2;
    let mut raw = Vec::new();
    loop {
        let header = idat[start];
        assert_eq!(header & 0b110, 0, "stored block");
        let length = u16_le(&idat[start + 1..]) as usize;
        let complement = u16_le(&idat[start + 3..]);
        assert_eq!(complement, !(length as u16), "block length complement");
        start += 5;
        raw.extend_from_slice(&idat[start..start + length]);
        start += length;
        if header & 1 == 1 {
            break;
        }
    }
    assert_eq!(u32_from(&idat[start..]), adler32(&raw), "adler trailer");
    assert_eq!(start + 4, idat.len(), "trailing zlib bytes");

    let stride = 3 * width as usize;
    assert_eq!(raw.len(), height as usize * (1 + stride), "scanline bytes");
    let mut pixels = Vec::new();
    for row in 0..height as usize {
        let row_start = row * (1 + stride);
        assert_eq!(raw[row_start], 0, "filter byte of row {row}");
        for column in 0..width as usize {
            let pixel = row_start + 1 + column * 3;
            pixels.push([raw[pixel], raw[pixel + 1], raw[pixel + 2]]);
        }
    }
    (width, height, pixels)
}

fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).expect("ppm is text");
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"), "ppm magic");
    let width: usize = tokens.next().unwrap().parse().unwrap();
    let height: usize = tokens.next().unwrap().parse().unwrap();
    assert_eq!(tokens.next(), Some("255"), "ppm maximum");
    let mut pixels = Vec::new();
    for _ in 0..width * height {
        let red = tokens.next().unwrap().parse().unwrap();
        let green = tokens.next().unwrap().parse().unwrap();
        let blue = tokens.next().unwrap().parse().unwrap();
        pixels.push([red, green, blue]);
    }
    pixels
}
