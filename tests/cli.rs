//! Command-line behaviour of the binary: output formats, PNG pixels and rejected input.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// A scratch directory that removes itself, and its files, when the test ends.
struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("toy-raytracer-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).expect("create scratch directory");
        ScratchDir { path }
    }

    fn join(&self, file: &str) -> PathBuf {
        self.path.join(file)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Run the built binary with the arguments and return its captured output.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toy-raytracer"))
        .args(args)
        .output()
        .expect("run the toy-raytracer binary")
}

/// The standard reflected CRC-32 used by PNG chunks.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in data {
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

/// The Adler-32 checksum of the uncompressed data, as the zlib trailer stores it.
fn adler32(data: &[u8]) -> u32 {
    let mut a = 1_u32;
    let mut b = 0_u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Decode a PNG this writer produces: signature, chunks, checksums and stored blocks.
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(bytes[..8], PNG_SIGNATURE, "png signature");

    let mut offset = 8;
    let mut header = Vec::new();
    let mut idat = None;
    loop {
        let length = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = &bytes[offset + 4..offset + 8];
        let data = &bytes[offset + 8..offset + 8 + length];
        let stored_crc = u32::from_be_bytes(
            bytes[offset + 8 + length..offset + 12 + length]
                .try_into()
                .unwrap(),
        );

        let mut checked = Vec::new();
        checked.extend_from_slice(kind);
        checked.extend_from_slice(data);
        assert_eq!(stored_crc, crc32(&checked), "chunk crc for {kind:?}");

        match kind {
            b"IHDR" => header.extend_from_slice(data),
            b"IDAT" => {
                assert!(idat.is_none(), "one IDAT chunk");
                idat = Some(data);
            }
            b"IEND" => break,
            _ => panic!("unexpected chunk {kind:?}"),
        }
        offset += 12 + length;
    }

    assert_eq!(header.len(), 13, "IHDR data length");
    let width = u32::from_be_bytes(header[0..4].try_into().unwrap());
    let height = u32::from_be_bytes(header[4..8].try_into().unwrap());
    assert_eq!(
        &header[8..13],
        &[8, 2, 0, 0, 0],
        "bit depth, colour type, compression, filter, interlace"
    );

    let idat = idat.expect("IDAT chunk");
    assert_eq!(&idat[..2], &[0x78, 0x01], "zlib header");
    let trailer = &idat[idat.len() - 4..];
    let raw = inflate_stored(&idat[2..idat.len() - 4]);
    assert_eq!(
        u32::from_be_bytes(trailer.try_into().unwrap()),
        adler32(&raw),
        "adler-32 trailer"
    );

    let width = width as usize;
    let height = height as usize;
    let row_bytes = 1 + width * 3;
    assert_eq!(raw.len(), row_bytes * height, "raw scanline length");
    let mut pixels = Vec::with_capacity(width * height);
    for row in 0..height {
        let start = row * row_bytes;
        assert_eq!(raw[start], 0, "filter byte of row {row}");
        for column in 0..width {
            let pixel = start + 1 + column * 3;
            pixels.push([raw[pixel], raw[pixel + 1], raw[pixel + 2]]);
        }
    }
    (width as u32, height as u32, pixels)
}

/// Inflate a zlib stream made only of stored deflate blocks.
fn inflate_stored(data: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    let mut offset = 0;
    loop {
        let header = data[offset];
        let is_final = header & 1 == 1;
        assert_eq!(header & !1, 0, "stored block type");
        let length = u16::from_le_bytes(data[offset + 1..offset + 3].try_into().unwrap());
        let complement = u16::from_le_bytes(data[offset + 3..offset + 5].try_into().unwrap());
        assert_eq!(complement, !length, "LEN and NLEN pair");
        let start = offset + 5;
        raw.extend_from_slice(&data[start..start + length as usize]);
        offset = start + length as usize;
        if is_final {
            break;
        }
    }
    assert_eq!(offset, data.len(), "no bytes after the final block");
    raw
}

/// Read a P3 PPM with maximum value 255 into RGB triples.
fn read_ppm(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = std::str::from_utf8(bytes).expect("ppm is text");
    let mut tokens = text.split_whitespace();
    assert_eq!(tokens.next(), Some("P3"), "ppm magic");
    let width: usize = tokens.next().unwrap().parse().unwrap();
    let height: usize = tokens.next().unwrap().parse().unwrap();
    assert_eq!(tokens.next(), Some("255"), "ppm maximum value");
    let mut pixels = Vec::with_capacity(width * height);
    for _ in 0..width * height {
        let red = tokens.next().unwrap().parse().unwrap();
        let green = tokens.next().unwrap().parse().unwrap();
        let blue = tokens.next().unwrap().parse().unwrap();
        pixels.push([red, green, blue]);
    }
    assert_eq!(tokens.next(), None, "no trailing ppm data");
    pixels
}

#[test]
fn writes_a_png_whose_pixels_match_the_ppm_render() {
    let scratch = ScratchDir::new("match");
    let png_path = scratch.join("match.png");
    let ppm_path = scratch.join("match.ppm");
    let png_arg = png_path.to_str().unwrap();
    let ppm_arg = ppm_path.to_str().unwrap();

    let run_args = |output: &str| {
        run(&[
            "--width",
            "8",
            "--height",
            "4",
            "--samples",
            "1",
            "--output",
            output,
        ])
    };
    assert!(run_args(png_arg).status.success(), "png render succeeds");
    assert!(run_args(ppm_arg).status.success(), "ppm render succeeds");

    let (width, height, png_pixels) = decode_png(&fs::read(&png_path).unwrap());
    assert_eq!((width, height), (8, 4), "png size");
    let ppm_pixels = read_ppm(&fs::read(&ppm_path).unwrap());
    assert_eq!(png_pixels.len(), ppm_pixels.len(), "pixel count");

    let centre = (4 / 2) * 8 + 8 / 2;
    let last = 8 * 4 - 1;
    for index in [0, centre, last] {
        assert_eq!(
            png_pixels[index], ppm_pixels[index],
            "pixel {index} matches between png and ppm"
        );
    }
}

#[test]
fn rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit() {
    let scratch = ScratchDir::new("reject");
    let output = scratch.join("rejected.png");
    let output_arg = output.to_str().unwrap();

    for args in [
        ["--nonsense", "value", "--output", output_arg],
        ["--width", "wide", "--output", output_arg],
        ["--samples", "0", "--output", output_arg],
    ] {
        let result = run(&args);
        assert!(!result.status.success(), "exit is non-zero for {args:?}");
        assert!(!result.stderr.is_empty(), "usage message for {args:?}");
        assert!(!output.exists(), "no file is written for {args:?}");
    }
}

#[test]
fn selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win() {
    let scratch = ScratchDir::new("format");
    let base = ["--width", "8", "--height", "4", "--samples", "1"];
    let render_with = |extra: &[&str]| {
        let args = base
            .iter()
            .chain(extra.iter())
            .copied()
            .collect::<Vec<&str>>();
        run(&args)
    };

    let png_path = scratch.join("a.png");
    let png_arg = png_path.to_str().unwrap();
    let result = render_with(&["--output", png_arg]);
    assert!(result.status.success(), "png extension succeeds");
    assert!(
        fs::read(&png_path).unwrap().starts_with(&PNG_SIGNATURE),
        "png extension writes a png"
    );

    let ppm_path = scratch.join("a.ppm");
    let ppm_arg = ppm_path.to_str().unwrap();
    let result = render_with(&["--output", ppm_arg]);
    assert!(result.status.success(), "ppm extension succeeds");
    assert!(
        fs::read(&ppm_path).unwrap().starts_with(b"P3"),
        "ppm extension writes a ppm"
    );

    let explicit_path = scratch.join("b.png");
    let explicit_arg = explicit_path.to_str().unwrap();
    let result = render_with(&["--format", "ppm", "--output", explicit_arg]);
    assert!(result.status.success(), "explicit format succeeds");
    assert!(
        fs::read(&explicit_path).unwrap().starts_with(b"P3"),
        "explicit ppm wins over the png extension"
    );

    let unknown_path = scratch.join("a.jpg");
    let unknown_arg = unknown_path.to_str().unwrap();
    let result = render_with(&["--output", unknown_arg]);
    assert!(
        !result.status.success(),
        "an unknown extension exits non-zero"
    );
    assert!(
        !unknown_path.exists(),
        "an unknown extension writes no file"
    );
}

#[test]
fn reports_progress_on_standard_error_and_keeps_standard_output_empty() {
    let scratch = ScratchDir::new("progress");
    let output = scratch.join("progress.png");
    let output_arg = output.to_str().unwrap();

    let result = run(&[
        "--width",
        "8",
        "--height",
        "4",
        "--samples",
        "1",
        "--output",
        output_arg,
    ]);
    assert!(result.status.success(), "the render succeeds");
    assert!(result.stdout.is_empty(), "standard output stays empty");
    assert!(!result.stderr.is_empty(), "progress goes to standard error");
    assert_eq!(
        result.stderr.last(),
        Some(&b'\n'),
        "the progress line ends with a newline"
    );
    assert!(output.exists(), "the image file is written");
}
