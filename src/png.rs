//! A PNG writer that stores pixels without compression and without an external crate.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

/// Write `width` by `height` RGB pixels as a PNG: one IDAT chunk holding zlib data made of
/// stored deflate blocks.
pub fn write_png(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    out.write_all(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])?;

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&(width as u32).to_be_bytes());
    header.extend_from_slice(&(height as u32).to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &header)?;

    let raw = scanlines(width, height, pixels);
    write_chunk(out, b"IDAT", &zlib_stream(&raw))?;
    write_chunk(out, b"IEND", &[])
}

/// One filter byte and three pixel bytes per row, row by row from the top.
fn scanlines(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(height * (1 + width * 3));
    for row in 0..height {
        raw.push(0);
        for column in 0..width {
            let pixel = pixels[row * width + column];
            raw.push(to_byte(pixel.x));
            raw.push(to_byte(pixel.y));
            raw.push(to_byte(pixel.z));
        }
    }
    raw
}

/// A zlib stream with a stored deflate block per 65535 bytes of raw data.
fn zlib_stream(raw: &[u8]) -> Vec<u8> {
    let mut stream = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        stream.push(if blocks.peek().is_none() { 1 } else { 0 });
        let length = block.len() as u16;
        stream.extend_from_slice(&length.to_le_bytes());
        stream.extend_from_slice(&(!length).to_le_bytes());
        stream.extend_from_slice(block);
    }
    stream.extend_from_slice(&adler32(raw).to_be_bytes());
    stream
}

fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    let mut checked = Vec::with_capacity(4 + data.len());
    checked.extend_from_slice(kind);
    checked.extend_from_slice(data);
    out.write_all(&crc32(&checked).to_be_bytes())
}

/// CRC-32 with the reflected polynomial used by PNG.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Adler-32 of the raw scanline data, with modulus 65521.
fn adler32(bytes: &[u8]) -> u32 {
    let mut first = 1u32;
    let mut second = 0u32;
    for &byte in bytes {
        first = (first + u32::from(byte)) % 65521;
        second = (second + first) % 65521;
    }
    (second << 16) | first
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crc_matches_a_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn the_adler_matches_a_known_value() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn every_scanline_starts_with_a_zero_filter() {
        let pixels = vec![Colour::new(1.0, 0.0, 0.0); 4];
        assert_eq!(
            scanlines(2, 2, &pixels),
            vec![0, 255, 0, 0, 255, 0, 0, 0, 255, 0, 0, 255, 0, 0]
        );
    }
}
