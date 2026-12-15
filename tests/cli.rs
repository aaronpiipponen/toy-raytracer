//! Integration tests that run the built binary.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run<S: AsRef<str>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args.iter().map(|a| a.as_ref()))
        .output()
        .expect("the binary runs")
}

fn joined<'a>(parts: &[&'a [&'a str]]) -> Vec<&'a str> {
    parts.iter().flat_map(|part| part.iter().copied()).collect()
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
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

/// Decodes the stored-deflate PNG the program writes, verifying every chunk CRC
/// and the Adler-32, and returns its pixels as (r, g, b) rows.
fn decode_png(bytes: &[u8]) -> (usize, usize, Vec<[u8; 3]>) {
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut pos = 8;
    let mut width = 0;
    let mut height = 0;
    let mut idat: Vec<u8> = Vec::new();
    while pos < bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let data = &bytes[pos + 8..pos + 8 + len];
        let crc = u32::from_be_bytes(bytes[pos + 8 + len..pos + 12 + len].try_into().unwrap());
        let mut crc_data = kind.to_vec();
        crc_data.extend_from_slice(data);
        assert_eq!(crc32(&crc_data), crc, "chunk CRC");
        match kind {
            b"IHDR" => {
                width = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
                height = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
                assert_eq!(data[8], 8);
                assert_eq!(data[9], 2);
            }
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => assert_eq!(len, 0),
            other => panic!("unexpected chunk {other:?}"),
        }
        pos += 12 + len;
    }
    assert_eq!(&idat[..2], &[0x78, 0x01]);
    let mut raw: Vec<u8> = Vec::new();
    let mut block_pos = 2;
    loop {
        let header = idat[block_pos];
        let len =
            u16::from_le_bytes(idat[block_pos + 1..block_pos + 3].try_into().unwrap()) as usize;
        let nlen = u16::from_le_bytes(idat[block_pos + 3..block_pos + 5].try_into().unwrap());
        assert_eq!(nlen, !(len as u16));
        raw.extend_from_slice(&idat[block_pos + 5..block_pos + 5 + len]);
        block_pos += 5 + len;
        if header == 0x01 {
            break;
        }
        assert_eq!(header, 0x00);
    }
    let expected_adler = u32::from_be_bytes(idat[block_pos..block_pos + 4].try_into().unwrap());
    assert_eq!(adler32(&raw), expected_adler);
    let stride = 1 + 3 * width;
    assert_eq!(raw.len(), stride * height);
    let mut pixels = Vec::new();
    for row in raw.chunks(stride) {
        assert_eq!(row[0], 0);
        for pixel in row[1..].chunks(3) {
            pixels.push([pixel[0], pixel[1], pixel[2]]);
        }
    }
    (width, height, pixels)
}

fn parse_ppm(text: &str) -> (usize, usize, Vec<[u8; 3]>) {
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"));
    let width: usize = tokens.next().unwrap().parse().unwrap();
    let height: usize = tokens.next().unwrap().parse().unwrap();
    assert_eq!(tokens.next(), Some("255"));
    let mut pixels = Vec::new();
    while let (Some(r), Some(g), Some(b)) = (tokens.next(), tokens.next(), tokens.next()) {
        pixels.push([r.parse().unwrap(), g.parse().unwrap(), b.parse().unwrap()]);
    }
    (width, height, pixels)
}

#[test]
fn a_png_from_the_program_matches_the_ppm_pixels() {
    let dir = scratch_dir("pngmatchesppm");
    let png_path = dir.join("image.png");
    let ppm_path = dir.join("image.ppm");
    let common = ["--width", "16", "--height", "8", "--samples", "2"];
    let png_out = run(&joined(&[
        &common,
        &["--output", png_path.to_str().unwrap()],
    ]));
    assert!(
        png_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&png_out.stderr)
    );
    assert!(png_out.stdout.is_empty());
    let ppm_out = run(&joined(&[
        &common,
        &["--output", ppm_path.to_str().unwrap()],
    ]));
    assert!(ppm_out.status.success());
    assert!(ppm_out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&ppm_out.stderr).contains("Rendering:"));

    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).unwrap());
    assert_eq!((width, height), (16, 8));
    let (_, _, ppm_pixels) = parse_ppm(&fs::read_to_string(&ppm_path).unwrap());
    for &row in &[0usize, 1, 4, 7] {
        for &column in &[0usize, 3, 8, 15] {
            let index = row * width + column;
            assert_eq!(png_pixels[index], ppm_pixels[index], "pixel {row},{column}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_output_extension_selects_the_format_and_an_explicit_format_wins() {
    let dir = scratch_dir("formatselection");
    let tiny = ["--width", "4", "--height", "3", "--samples", "1"];

    let ppm_by_extension = dir.join("by-extension.ppm");
    let out = run(&joined(&[
        &tiny,
        &["--output", ppm_by_extension.to_str().unwrap()],
    ]));
    assert!(out.status.success());
    assert!(fs::read_to_string(&ppm_by_extension)
        .unwrap()
        .starts_with("P3"));

    let png_despite_extension = dir.join("despite.ppm");
    let out = run(&joined(&[
        &tiny,
        &[
            "--output",
            png_despite_extension.to_str().unwrap(),
            "--format",
            "png",
        ],
    ]));
    assert!(out.status.success());
    assert_eq!(
        &fs::read(&png_despite_extension).unwrap()[..8],
        &[137, 80, 78, 71, 13, 10, 26, 10]
    );

    let ppm_despite_extension = dir.join("despite.png");
    let out = run(&joined(&[
        &tiny,
        &[
            "--output",
            ppm_despite_extension.to_str().unwrap(),
            "--format",
            "ppm",
        ],
    ]));
    assert!(out.status.success());
    assert!(fs::read_to_string(&ppm_despite_extension)
        .unwrap()
        .starts_with("P3"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bad_options_exit_non_zero_and_create_no_output_file() {
    let dir = scratch_dir("badopt");
    let cases: Vec<Vec<String>> = vec![
        vec!["--bogus".into()],
        vec!["--width".into(), "abc".into()],
        vec!["--width".into(), "1".into()],
        vec!["--samples".into(), "0".into()],
        vec!["--format".into(), "gif".into()],
        vec!["--width".into()],
    ];
    for (index, case) in cases.iter().enumerate() {
        let output = dir.join(format!("case{index}.png"));
        let mut args: Vec<&str> = case.iter().map(String::as_str).collect();
        args.push("--output");
        args.push(output.to_str().unwrap());
        // A missing-value case must keep --width last, so run it without --output.
        let out = if case == &vec!["--width".to_string()] {
            run(&["--width"])
        } else {
            run(&args)
        };
        assert!(!out.status.success(), "case {case:?}");
        assert_eq!(out.status.code(), Some(2), "case {case:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("usage"),
            "case {case:?} stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stdout.is_empty());
        assert!(!output.exists(), "case {case:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_unknown_output_extension_without_a_format_is_an_error() {
    let dir = scratch_dir("badext");
    let output = dir.join("image.gif");
    let out = run(&[
        "--width",
        "4",
        "--height",
        "3",
        "--samples",
        "1",
        "--output",
        output.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage"));
    assert!(!output.exists());
    let _ = fs::remove_dir_all(&dir);
}
