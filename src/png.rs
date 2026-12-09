//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

/// Write the pixels as an 8-bit RGB PNG with no interlacing.
pub fn write_png(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    out.write_all(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])?;

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&(width as u32).to_be_bytes());
    header.extend_from_slice(&(height as u32).to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &header)?;

    let raw = raw_scanlines(width, height, pixels);
    let mut compressed = Vec::new();
    compressed.extend_from_slice(&[0x78, 0x01]);
    let mut blocks = raw.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        compressed.push(if blocks.peek().is_none() { 0x01 } else { 0x00 });
        let length = block.len() as u16;
        compressed.extend_from_slice(&length.to_le_bytes());
        compressed.extend_from_slice(&(!length).to_le_bytes());
        compressed.extend_from_slice(block);
    }
    compressed.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_chunk(out, b"IDAT", &compressed)?;

    write_chunk(out, b"IEND", &[])
}

/// The scanlines each prefixed with filter byte 0.
fn raw_scanlines(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(height * (1 + 3 * width));
    for row in 0..height {
        raw.push(0);
        for colour in &pixels[row * width..(row + 1) * width] {
            raw.push(to_byte(colour.x));
            raw.push(to_byte(colour.y));
            raw.push(to_byte(colour.z));
        }
    }
    raw
}

/// Write one chunk: length, type, data and the CRC-32 of type and data.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    let mut checksummed = Vec::with_capacity(4 + data.len());
    checksummed.extend_from_slice(kind);
    checksummed.extend_from_slice(data);
    out.write_all(&crc32(&checksummed).to_be_bytes())
}

/// The standard reflected CRC-32 with polynomial `0xEDB8_8320`.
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

/// The Adler-32 checksum of the data with modulus 65521.
fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for byte in data {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
