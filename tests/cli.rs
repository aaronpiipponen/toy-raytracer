//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("the scratch directory exists");
    dir
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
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
        "the PNG signature"
    );
    let mut offset = 8;
    let mut ihdr = None;
    let mut idat_chunks = 0;
    let mut idat = Vec::new();
    let mut saw_iend = false;
    while offset < bytes.len() {
        let length = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = &bytes[offset + 4..offset + 8];
        let data = &bytes[offset + 8..offset + 8 + length];
        let stored_crc = u32::from_be_bytes(
            bytes[offset + 8 + length..offset + 12 + length]
                .try_into()
                .unwrap(),
        );
        let mut crc_data = Vec::with_capacity(4 + length);
        crc_data.extend_from_slice(kind);
        crc_data.extend_from_slice(data);
        assert_eq!(stored_crc, crc32(&crc_data), "the chunk CRC-32");
        match kind {
            b"IHDR" => ihdr = Some(data.to_vec()),
            b"IDAT" => {
                idat_chunks += 1;
                idat.extend_from_slice(data);
            }
            b"IEND" => {
                assert!(data.is_empty(), "the IEND chunk is empty");
                saw_iend = true;
            }
            other => panic!("unexpected chunk {}", String::from_utf8_lossy(other)),
        }
        offset += 12 + length;
    }
    assert_eq!(offset, bytes.len(), "the chunk walk ends at the file end");
    assert!(saw_iend, "the IEND chunk is present");
    assert_eq!(idat_chunks, 1, "exactly one IDAT chunk");

    let ihdr = ihdr.expect("the IHDR chunk is present");
    assert_eq!(ihdr.len(), 13, "the IHDR data length");
    let width = u32::from_be_bytes(ihdr[0..4].try_into().unwrap());
    let height = u32::from_be_bytes(ihdr[4..8].try_into().unwrap());
    assert_eq!(ihdr[8], 8, "the bit depth");
    assert_eq!(ihdr[9], 2, "the colour type");
    assert_eq!(ihdr[10], 0, "the compression method");
    assert_eq!(ihdr[11], 0, "the filter method");
    assert_eq!(ihdr[12], 0, "the interlace method");

    assert_eq!(&idat[..2], &[0x78, 0x01], "the zlib header");
    let mut raw = Vec::new();
    let mut position = 2;
    loop {
        let header = idat[position];
        assert!(
            header == 0x00 || header == 0x01,
            "the stored-block header byte"
        );
        let is_final = header == 0x01;
        let length = u16::from_le_bytes(idat[position + 1..position + 3].try_into().unwrap());
        let complement = u16::from_le_bytes(idat[position + 3..position + 5].try_into().unwrap());
        assert_eq!(complement, !length, "the LEN and NLEN pair");
        let start = position + 5;
        let end = start + length as usize;
        raw.extend_from_slice(&idat[start..end]);
        position = end;
        if is_final {
            break;
        }
    }
    let stored_adler = u32::from_be_bytes(idat[position..position + 4].try_into().unwrap());
    assert_eq!(stored_adler, adler32(&raw), "the Adler-32 trailer");
    assert_eq!(
        position + 4,
        idat.len(),
        "the zlib stream ends after the trailer"
    );

    let stride = 1 + 3 * width as usize;
    assert_eq!(
        raw.len(),
        stride * height as usize,
        "the raw scanline length"
    );
    let mut pixels = Vec::new();
    for row in raw.chunks(stride) {
        assert_eq!(row[0], 0, "the filter byte of each scanline");
        for triple in row[1..].chunks_exact(3) {
            pixels.push([triple[0], triple[1], triple[2]]);
        }
    }
    (width, height, pixels)
}

fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = String::from_utf8(bytes.to_vec()).expect("the PPM output is text");
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"), "the PPM magic");
    let width: usize = tokens.next().unwrap().parse().unwrap();
    let height: usize = tokens.next().unwrap().parse().unwrap();
    assert_eq!(tokens.next(), Some("255"), "the PPM maximum value");
    let values: Vec<u8> = tokens.map(|token| token.parse().unwrap()).collect();
    assert_eq!(values.len(), 3 * width * height, "the PPM pixel count");
    values
        .chunks_exact(3)
        .map(|triple| [triple[0], triple[1], triple[2]])
        .collect()
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let dir = scratch_dir("match");
    let png_path = dir.join("match.png");
    let ppm_path = dir.join("match.ppm");
    let png_output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        &path_string(&png_path),
    ]);
    assert!(png_output.status.success(), "the PNG render succeeds");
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
        &path_string(&ppm_path),
    ]);
    assert!(ppm_output.status.success(), "the PPM render succeeds");

    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).unwrap());
    assert_eq!((width, height), (8, 4), "the PNG size");
    let ppm_pixels = read_ppm(&fs::read(&ppm_path).unwrap());

    let centre = (4 / 2) * 8 + 8 / 2;
    for index in [0, centre, 8 * 4 - 1] {
        assert_eq!(png_pixels[index], ppm_pixels[index], "pixel {index}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let dir = scratch_dir("reject");
    let rejected = dir.join("rejected.png");
    let rejected_path = path_string(&rejected);
    let cases: Vec<Vec<&str>> = vec![
        vec!["--nonsense", "--output", &rejected_path],
        vec!["--width", "wide", "--output", &rejected_path],
        vec!["--samples", "0", "--output", &rejected_path],
    ];
    for args in &cases {
        let output = run(args);
        assert!(!output.status.success(), "the run for {args:?} fails");
        assert!(
            !output.stderr.is_empty(),
            "the run for {args:?} reports an error"
        );
        assert!(!rejected.exists(), "no output file is written for {args:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let dir = scratch_dir("format");
    let png_path = dir.join("a.png");
    let output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        &path_string(&png_path),
    ]);
    assert!(output.status.success(), "the PNG render succeeds");
    let bytes = fs::read(&png_path).unwrap();
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        "the PNG signature"
    );

    let ppm_path = dir.join("a.ppm");
    let output = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        &path_string(&ppm_path),
    ]);
    assert!(output.status.success(), "the PPM render succeeds");
    assert!(
        fs::read(&ppm_path).unwrap().starts_with(b"P3"),
        "the PPM text"
    );

    let explicit_path = dir.join("b.png");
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
        &path_string(&explicit_path),
    ]);
    assert!(
        output.status.success(),
        "the explicit-format render succeeds"
    );
    assert!(
        fs::read(&explicit_path).unwrap().starts_with(b"P3"),
        "the PPM text"
    );

    let jpg_path = dir.join("a.jpg");
    let output = run(&["--output", &path_string(&jpg_path)]);
    assert!(!output.status.success(), "the jpg output is rejected");
    assert!(!jpg_path.exists(), "no jpg file is written");
    let _ = fs::remove_dir_all(&dir);
}
