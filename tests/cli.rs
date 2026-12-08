//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::path::PathBuf;
use std::process::Output;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

fn run(args: &[&str]) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch directory is created");
    dir
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let dir = scratch_dir("png-match");

    let png_path = dir.join("match.png");
    let png_path = png_path.to_str().expect("the scratch path is UTF-8");
    let png_run = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        png_path,
    ]);
    assert!(
        png_run.status.success(),
        "the PNG render succeeds: {png_run:?}"
    );
    assert!(
        png_run.stdout.is_empty(),
        "standard output carries no image bytes"
    );
    assert!(
        !png_run.stderr.is_empty(),
        "the progress line reaches standard error"
    );
    assert!(
        png_run.stderr.contains(&b'\r'),
        "each row overwrites the one line"
    );
    assert!(
        png_run.stderr.ends_with(b"\n"),
        "the progress line is terminated"
    );

    let png_bytes = std::fs::read(png_path).expect("the PNG file exists");
    let (png_width, png_height, png_pixels) = decode_png(&png_bytes);
    assert_eq!((png_width, png_height), (8, 4), "the PNG dimensions");

    let ppm_path = dir.join("match.ppm");
    let ppm_path = ppm_path.to_str().expect("the scratch path is UTF-8");
    let ppm_run = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        ppm_path,
    ]);
    assert!(
        ppm_run.status.success(),
        "the PPM render succeeds: {ppm_run:?}"
    );
    let ppm_bytes = std::fs::read(ppm_path).expect("the PPM file exists");
    let (_, _, ppm_pixels) = read_ppm(&ppm_bytes);

    for index in [0, (4 / 2) * 8 + 8 / 2, 8 * 4 - 1] {
        assert_eq!(
            png_pixels[index], ppm_pixels[index],
            "pixel {index} matches the PPM render"
        );
    }

    std::fs::remove_dir_all(&dir).expect("the scratch directory is removed");
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let dir = scratch_dir("rejected");
    let output = dir.join("rejected.png");
    let output = output.to_str().expect("the scratch path is UTF-8");

    let cases: [&[&str]; 3] = [
        &["--nonsense", "--output", output],
        &["--width", "wide", "--output", output],
        &["--samples", "0", "--output", output],
    ];
    for args in cases {
        let result = run(args);
        assert!(!result.status.success(), "rejects {args:?}");
        assert!(!result.stderr.is_empty(), "reports an error for {args:?}");
        assert!(
            !std::path::Path::new(output).exists(),
            "writes no file for {args:?}"
        );
    }

    std::fs::remove_dir_all(&dir).expect("the scratch directory is removed");
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let dir = scratch_dir("format");

    let png_path = dir.join("a.png");
    let png_path = png_path.to_str().expect("the scratch path is UTF-8");
    assert!(
        run(&["--width", "2", "--height", "2", "--output", png_path])
            .status
            .success()
    );
    let png_bytes = std::fs::read(png_path).expect("the PNG file exists");
    assert!(
        png_bytes.starts_with(&PNG_SIGNATURE),
        "a png extension writes PNG"
    );

    let ppm_path = dir.join("a.ppm");
    let ppm_path = ppm_path.to_str().expect("the scratch path is UTF-8");
    assert!(
        run(&["--width", "2", "--height", "2", "--output", ppm_path])
            .status
            .success()
    );
    let ppm_bytes = std::fs::read(ppm_path).expect("the PPM file exists");
    assert!(ppm_bytes.starts_with(b"P3"), "a ppm extension writes P3");

    let forced_path = dir.join("b.png");
    let forced_path = forced_path.to_str().expect("the scratch path is UTF-8");
    assert!(run(&[
        "--width",
        "2",
        "--height",
        "2",
        "--format",
        "ppm",
        "--output",
        forced_path,
    ])
    .status
    .success());
    let forced_bytes = std::fs::read(forced_path).expect("the forced-format file exists");
    assert!(
        forced_bytes.starts_with(b"P3"),
        "an explicit ppm format wins over the png extension"
    );

    let jpg_path = dir.join("a.jpg");
    let jpg_path = jpg_path.to_str().expect("the scratch path is UTF-8");
    let result = run(&["--output", jpg_path]);
    assert!(!result.status.success(), "an unknown extension is rejected");
    assert!(
        !std::path::Path::new(jpg_path).exists(),
        "an unknown extension writes no file"
    );

    std::fs::remove_dir_all(&dir).expect("the scratch directory is removed");
}

/// Decode the writer's PNG output, checking the chunks, checksums and stored blocks.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(&bytes[..8], &PNG_SIGNATURE, "the PNG signature");

    let mut offset = 8;
    let mut ihdr = None;
    let mut idat = Vec::new();
    let mut idat_chunks = 0;
    let mut seen_iend = false;
    while offset < bytes.len() {
        let length = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = &bytes[offset + 4..offset + 8];
        let data = &bytes[offset + 8..offset + 8 + length];
        let stored_crc = u32::from_be_bytes(
            bytes[offset + 8 + length..offset + 12 + length]
                .try_into()
                .unwrap(),
        );
        assert_eq!(crc32(kind, data), stored_crc, "the chunk CRC-32");
        match kind {
            b"IHDR" => ihdr = Some(data.to_vec()),
            b"IDAT" => {
                idat_chunks += 1;
                idat.extend_from_slice(data);
            }
            b"IEND" => seen_iend = true,
            other => panic!("unexpected chunk type {other:?}"),
        }
        offset += 12 + length;
    }
    assert!(seen_iend, "the IEND chunk");
    assert_eq!(idat_chunks, 1, "exactly one IDAT chunk");

    let ihdr = ihdr.expect("the IHDR chunk");
    let width = u32::from_be_bytes(ihdr[0..4].try_into().unwrap());
    let height = u32::from_be_bytes(ihdr[4..8].try_into().unwrap());
    assert_eq!(ihdr[8], 8, "8-bit samples");
    assert_eq!(ihdr[9], 2, "the truecolour RGB colour type");
    assert_eq!(ihdr[10], 0, "the compression method");
    assert_eq!(ihdr[11], 0, "the filter method");
    assert_eq!(ihdr[12], 0, "the interlace method");

    assert_eq!(&idat[..2], &[0x78, 0x01], "the zlib header");
    let mut position = 2;
    let mut raw = Vec::new();
    loop {
        let header = idat[position];
        position += 1;
        assert_eq!(header & 0b1111_1110, 0, "a stored deflate block");
        let final_block = header & 1 == 1;
        let length = u16::from_le_bytes(idat[position..position + 2].try_into().unwrap());
        let nlength = u16::from_le_bytes(idat[position + 2..position + 4].try_into().unwrap());
        position += 4;
        assert_eq!(nlength, !length, "the stored block length complement");
        raw.extend_from_slice(&idat[position..position + length as usize]);
        position += length as usize;
        if final_block {
            break;
        }
    }
    let stored_adler = u32::from_be_bytes(idat[position..position + 4].try_into().unwrap());
    position += 4;
    assert_eq!(position, idat.len(), "the zlib stream is fully consumed");
    assert_eq!(adler32(&raw), stored_adler, "the Adler-32 trailer");

    let row_bytes = 3 * width as usize;
    assert_eq!(
        raw.len(),
        height as usize * (1 + row_bytes),
        "the raw scanline length"
    );
    let mut pixels = Vec::new();
    for row in 0..height as usize {
        let start = row * (1 + row_bytes);
        assert_eq!(raw[start], 0, "the filter byte of row {row}");
        for column in 0..width as usize {
            let index = start + 1 + 3 * column;
            pixels.push([raw[index], raw[index + 1], raw[index + 2]]);
        }
    }
    (width, height, pixels)
}

/// Read the P3 text the PPM writer produces into its dimensions and pixels.
fn read_ppm(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    let text = std::str::from_utf8(bytes).expect("the PPM is text");
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"), "the P3 magic");
    let width: u32 = tokens.next().unwrap().parse().expect("the width");
    let height: u32 = tokens.next().unwrap().parse().expect("the height");
    assert_eq!(tokens.next(), Some("255"), "the maximum value");
    let channels: Vec<u8> = tokens
        .map(|token| token.parse().expect("a PPM channel"))
        .collect();
    assert_eq!(
        channels.len(),
        width as usize * height as usize * 3,
        "one colour triple per pixel"
    );
    let pixels = channels
        .chunks_exact(3)
        .map(|channels| [channels[0], channels[1], channels[2]])
        .collect();
    (width, height, pixels)
}

/// Return the standard reflected CRC-32 of the type bytes followed by the data.
fn crc32(kind: &[u8], data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in kind.iter().chain(data.iter()) {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Return the Adler-32 checksum of `data` with modulus 65521.
fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
