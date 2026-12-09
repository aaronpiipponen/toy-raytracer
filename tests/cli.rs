//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let scratch = ScratchDir::new("match");
    let png_path = scratch.join("match.png");
    let ppm_path = scratch.join("match.ppm");

    let png_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        path_text(&png_path),
    ]);
    assert!(png_output.status.success(), "{}", stderr(&png_output));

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
        path_text(&ppm_path),
    ]);
    assert!(ppm_output.status.success(), "{}", stderr(&ppm_output));

    let bytes = fs::read(&png_path).expect("the PNG file exists");
    let (width, height, png_pixels) = decode_png(&bytes);
    assert_eq!((width, height), (8, 4));
    let ppm_pixels = read_ppm(&fs::read(&ppm_path).expect("the PPM file exists"));
    assert_eq!(png_pixels.len(), ppm_pixels.len());

    for index in [0, 2 * 8 + 4, 8 * 4 - 1] {
        assert_eq!(png_pixels[index], ppm_pixels[index], "pixel {index}");
    }
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let scratch = ScratchDir::new("rejected");
    let path = scratch.join("rejected.png");
    let path = path_text(&path);

    for args in [
        vec!["--nonsense", "--output", path],
        vec!["--width", "wide", "--output", path],
        vec!["--samples", "0", "--output", path],
    ] {
        let output = run(&args);
        assert!(!output.status.success(), "rejects {args:?}");
        assert!(
            !output.stderr.is_empty(),
            "reports {args:?} on standard error"
        );
        assert!(!Path::new(path).exists(), "creates no image for {args:?}");
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let scratch = ScratchDir::new("formats");
    let png_path = scratch.join("a.png");
    let ppm_path = scratch.join("a.ppm");
    let explicit_path = scratch.join("b.png");
    let bad_path = scratch.join("a.jpg");

    let png_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        path_text(&png_path),
    ]);
    assert!(png_output.status.success(), "{}", stderr(&png_output));

    let ppm_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        path_text(&ppm_path),
    ]);
    assert!(ppm_output.status.success(), "{}", stderr(&ppm_output));

    let explicit_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--format",
        "ppm",
        "--output",
        path_text(&explicit_path),
    ]);
    assert!(
        explicit_output.status.success(),
        "{}",
        stderr(&explicit_output)
    );

    let png = fs::read(&png_path).expect("the PNG file exists");
    assert_eq!(&png[..8], &PNG_SIGNATURE, "the .png extension selects PNG");

    let ppm = fs::read(&ppm_path).expect("the PPM file exists");
    assert!(ppm.starts_with(b"P3"), "the .ppm extension selects PPM");

    let explicit = fs::read(&explicit_path).expect("the explicit-format file exists");
    assert!(
        explicit.starts_with(b"P3"),
        "an explicit --format wins over the extension"
    );

    let bad_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        path_text(&bad_path),
    ]);
    assert!(!bad_output.status.success(), "rejects an unknown extension");
    assert!(
        !bad_path.exists(),
        "creates no file for an unknown extension"
    );
}

/// Run the built binary with the given arguments.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn path_text(path: &Path) -> &str {
    path.to_str().expect("the scratch path is UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A temporary directory that is removed when the test ends.
struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).expect("the scratch directory is created");
        ScratchDir { path }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Decode the writer's PNG output, checking the signature, chunks and checksums.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(&bytes[..8], &PNG_SIGNATURE, "PNG signature");
    let mut position = 8;
    let mut header = None;
    let mut idat = None;
    let mut idat_count = 0;
    let mut ended = false;
    while position < bytes.len() {
        let length = u32::from_be_bytes(bytes[position..position + 4].try_into().unwrap()) as usize;
        let kind: [u8; 4] = bytes[position + 4..position + 8].try_into().unwrap();
        let data = &bytes[position + 8..position + 8 + length];
        let stored_crc = u32::from_be_bytes(
            bytes[position + 8 + length..position + 12 + length]
                .try_into()
                .unwrap(),
        );
        assert_eq!(crc32(&kind, data), stored_crc, "chunk {kind:?} checksum");

        match &kind {
            b"IHDR" => {
                assert_eq!(length, 13, "IHDR length");
                let width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                let height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                assert_eq!(data[8], 8, "bit depth");
                assert_eq!(data[9], 2, "colour type");
                assert_eq!(data[10], 0, "compression");
                assert_eq!(data[11], 0, "filter");
                assert_eq!(data[12], 0, "interlace");
                header = Some((width, height));
            }
            b"IDAT" => {
                idat_count += 1;
                idat = Some(data);
            }
            b"IEND" => {
                assert!(data.is_empty(), "IEND carries no data");
                ended = true;
            }
            other => panic!("unexpected chunk {other:?}"),
        }
        position += 12 + length;
    }
    assert!(ended, "the file ends with IEND");
    assert_eq!(idat_count, 1, "one IDAT chunk");
    let (width, height) = header.expect("IHDR is present");
    let zlib = idat.expect("IDAT is present");

    assert_eq!(&zlib[..2], &[0x78, 0x01], "zlib header");
    let stored_adler = u32::from_be_bytes(zlib[zlib.len() - 4..].try_into().unwrap());
    let mut blocks = &zlib[2..zlib.len() - 4];
    let mut raw = Vec::new();
    loop {
        assert!(!blocks.is_empty(), "the final block is flagged");
        let header = blocks[0];
        assert!(header == 0 || header == 1, "stored block header");
        let length = u16::from_le_bytes(blocks[1..3].try_into().unwrap()) as usize;
        let complement = u16::from_le_bytes(blocks[3..5].try_into().unwrap());
        assert_eq!(
            (length as u16) ^ complement,
            0xFFFF,
            "block length complement"
        );
        raw.extend_from_slice(&blocks[5..5 + length]);
        blocks = &blocks[5 + length..];
        if header == 1 {
            break;
        }
    }
    assert!(blocks.is_empty(), "the blocks fill the zlib stream");
    assert_eq!(adler32(&raw), stored_adler, "zlib checksum");

    let width = width as usize;
    let height = height as usize;
    let stride = 1 + 3 * width;
    assert_eq!(raw.len(), height * stride, "raw data holds every scanline");
    let mut pixels = Vec::with_capacity(width * height);
    for row in 0..height {
        let line = &raw[row * stride..(row + 1) * stride];
        assert_eq!(line[0], 0, "scanline filter");
        for column in 0..width {
            let start = 1 + 3 * column;
            pixels.push([line[start], line[start + 1], line[start + 2]]);
        }
    }
    (width as u32, height as u32, pixels)
}

/// Read a P3 PPM into its RGB triples.
fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).expect("the PPM is text");
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"));
    let _width = tokens.next().expect("the PPM states its width");
    let _height = tokens.next().expect("the PPM states its height");
    assert_eq!(tokens.next(), Some("255"));
    let channels = tokens
        .map(|token| token.parse::<u8>().expect("a channel byte"))
        .collect::<Vec<u8>>();
    channels
        .chunks_exact(3)
        .map(|chunk| [chunk[0], chunk[1], chunk[2]])
        .collect()
}

fn crc32(kind: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in kind.iter().chain(data.iter()) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MODULUS: u32 = 65521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + u32::from(byte)) % MODULUS;
        b = (b + a) % MODULUS;
    }
    (b << 16) | a
}
