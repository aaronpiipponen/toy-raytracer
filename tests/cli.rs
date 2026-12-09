//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let scratch = ScratchDir::new("png-matches-ppm");
    let png_path = scratch.path().join("match.png");
    let ppm_path = scratch.path().join("match.ppm");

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
    assert!(png_run.status.success(), "png run failed: {png_run:?}");

    let png = decode_png(&fs::read(&png_path).expect("the png is written"));
    assert_eq!((png.0, png.1), (8, 4));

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
    assert!(ppm_run.status.success(), "ppm run failed: {ppm_run:?}");

    let ppm = read_p3(&fs::read(&ppm_path).expect("the ppm is written"));
    assert_eq!(ppm.len(), 8 * 4);

    for index in [0, (4 / 2) * 8 + 8 / 2, 8 * 4 - 1] {
        assert_eq!(png.2[index], ppm[index], "pixel {index} differs");
    }
}

#[test]
fn reports_row_progress_on_standard_error_and_keeps_standard_output_clean() {
    let scratch = ScratchDir::new("progress");
    let output_path = scratch.path().join("progress.png");

    let result = run(&[
        "--width",
        "4",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        output_path.to_str().unwrap(),
    ]);

    assert!(result.status.success(), "render failed: {result:?}");
    assert!(
        result.stdout.is_empty(),
        "standard output carried bytes: {:?}",
        result.stdout
    );
    assert!(
        !result.stderr.is_empty(),
        "standard error carried no progress"
    );
    assert!(
        result.stderr.contains(&b'\r'),
        "the progress line is not rewritten in place: {:?}",
        result.stderr
    );
    assert!(
        result.stderr.ends_with(b"\n"),
        "the progress line is not terminated: {:?}",
        result.stderr
    );
    assert!(output_path.exists(), "the image is written");
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let scratch = ScratchDir::new("rejects-bad-input");
    let output = scratch.path().join("rejected.png");
    let output = output.to_str().unwrap();

    let runs = [
        vec!["--nonsense", "--output", output],
        vec!["--width", "wide", "--output", output],
        vec!["--samples", "0", "--output", output],
    ];
    for args in runs {
        let result = run(&args);
        assert!(!result.status.success(), "{args:?} exited zero");
        assert!(
            !result.stderr.is_empty(),
            "{args:?} wrote no standard error"
        );
        assert!(
            !scratch.path().join("rejected.png").exists(),
            "{args:?} created the output file"
        );
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let scratch = ScratchDir::new("format-selection");
    let base = ["--width", "4", "--height", "2", "--samples", "1"];

    let png_path = scratch.path().join("a.png");
    let mut args = base.to_vec();
    args.extend(["--output", png_path.to_str().unwrap()]);
    assert!(run(&args).status.success());
    assert!(fs::read(&png_path).unwrap().starts_with(&PNG_SIGNATURE));

    let ppm_path = scratch.path().join("a.ppm");
    let mut args = base.to_vec();
    args.extend(["--output", ppm_path.to_str().unwrap()]);
    assert!(run(&args).status.success());
    assert!(fs::read(&ppm_path).unwrap().starts_with(b"P3"));

    let explicit_path = scratch.path().join("b.png");
    let mut args = base.to_vec();
    args.extend([
        "--format",
        "ppm",
        "--output",
        explicit_path.to_str().unwrap(),
    ]);
    assert!(run(&args).status.success());
    assert!(fs::read(&explicit_path).unwrap().starts_with(b"P3"));

    let unknown_path = scratch.path().join("a.jpg");
    let mut args = base.to_vec();
    args.extend(["--output", unknown_path.to_str().unwrap()]);
    assert!(!run(&args).status.success());
    assert!(!unknown_path.exists());
}

/// A scratch directory named for the test and this process, removed when the test ends.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).expect("create the scratch directory");
        ScratchDir(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Run the built binary with `args` and wait for it.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("run the binary")
}

/// Read a PNG this writer produces, checking its framing and returning its size and RGB pixels.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert!(bytes.starts_with(&PNG_SIGNATURE), "png signature");

    let mut offset = 8;
    let mut ihdr = None;
    let mut idat = Vec::new();
    let mut idat_count = 0;
    let mut saw_iend = false;
    while offset < bytes.len() {
        let length = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = &bytes[offset + 4..offset + 8];
        let data = &bytes[offset + 8..offset + 8 + length];
        let expected = u32::from_be_bytes(
            bytes[offset + 8 + length..offset + 12 + length]
                .try_into()
                .unwrap(),
        );
        let mut checked = kind.to_vec();
        checked.extend_from_slice(data);
        assert_eq!(
            crc32(&checked),
            expected,
            "crc of {}",
            String::from_utf8_lossy(kind)
        );
        match kind {
            b"IHDR" => ihdr = Some(data),
            b"IDAT" => {
                idat_count += 1;
                idat.extend_from_slice(data);
            }
            b"IEND" => saw_iend = true,
            _ => panic!("unexpected chunk {}", String::from_utf8_lossy(kind)),
        }
        offset += 12 + length;
    }
    assert_eq!(offset, bytes.len(), "chunks cover the file");
    assert!(saw_iend, "IEND is present");
    assert_eq!(idat_count, 1, "one IDAT chunk");

    let ihdr = ihdr.expect("IHDR is present");
    let width = u32::from_be_bytes(ihdr[0..4].try_into().unwrap());
    let height = u32::from_be_bytes(ihdr[4..8].try_into().unwrap());
    assert_eq!(ihdr[8], 8, "bit depth");
    assert_eq!(ihdr[9], 2, "colour type");
    assert_eq!(ihdr[10], 0, "compression");
    assert_eq!(ihdr[11], 0, "filter method");
    assert_eq!(ihdr[12], 0, "interlace");

    assert_eq!(idat[0..2], [0x78, 0x01], "zlib header");
    let mut raw = Vec::new();
    let mut position = 2;
    loop {
        let flag = idat[position];
        position += 1;
        assert!(flag <= 1, "stored deflate block flag");
        let length = u16::from_le_bytes(idat[position..position + 2].try_into().unwrap());
        position += 2;
        let complement = u16::from_le_bytes(idat[position..position + 2].try_into().unwrap());
        position += 2;
        assert_eq!(complement, !length, "stored block length complement");
        raw.extend_from_slice(&idat[position..position + length as usize]);
        position += length as usize;
        if flag == 1 {
            break;
        }
    }
    let checksum = u32::from_be_bytes(idat[position..position + 4].try_into().unwrap());
    position += 4;
    assert_eq!(position, idat.len(), "zlib stream is consumed");
    assert_eq!(checksum, adler32(&raw), "adler-32 trailer");

    let width = width as usize;
    let height = height as usize;
    assert_eq!(raw.len(), height * (1 + 3 * width), "scanline bytes");
    let mut pixels = Vec::with_capacity(width * height);
    for row in 0..height {
        let start = row * (1 + 3 * width);
        assert_eq!(raw[start], 0, "filter byte of row {row}");
        for column in 0..width {
            let pixel = start + 1 + 3 * column;
            pixels.push([raw[pixel], raw[pixel + 1], raw[pixel + 2]]);
        }
    }
    (width as u32, height as u32, pixels)
}

/// Read a binary-free P3 image's RGB pixels.
fn read_p3(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).expect("ppm is text");
    let mut fields = text.split_whitespace();
    assert_eq!(fields.next(), Some("P3"));
    let width: usize = fields.next().unwrap().parse().unwrap();
    let height: usize = fields.next().unwrap().parse().unwrap();
    assert_eq!(fields.next(), Some("255"));

    let mut pixels = Vec::with_capacity(width * height);
    for _ in 0..width * height {
        let red = fields.next().unwrap().parse().unwrap();
        let green = fields.next().unwrap().parse().unwrap();
        let blue = fields.next().unwrap().parse().unwrap();
        pixels.push([red, green, blue]);
    }
    assert!(fields.next().is_none(), "no trailing ppm fields");
    pixels
}

/// Compute the reflected CRC-32 of `bytes` with the PNG polynomial.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc ^ 0xFFFF_FFFF
}

/// Compute the Adler-32 checksum of `bytes` with modulus 65521.
fn adler32(bytes: &[u8]) -> u32 {
    const MODULUS: u32 = 65521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in bytes {
        a = (a + byte as u32) % MODULUS;
        b = (b + a) % MODULUS;
    }
    (b << 16) | a
}
