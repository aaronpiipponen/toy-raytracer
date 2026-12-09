//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// Write the pixels as an 8-bit RGB PNG with one stored-block IDAT chunk.
///
/// `pixels` holds `width * height` colours in row order from the top.
pub fn write_png(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    out.write_all(&SIGNATURE)?;

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&(width as u32).to_be_bytes());
    header.extend_from_slice(&(height as u32).to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &header)?;

    let raw = scanlines(width, height, pixels);
    let mut zlib = Vec::new();
    zlib.extend_from_slice(&[0x78, 0x01]);
    write_stored_blocks(&mut zlib, &raw);
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_chunk(out, b"IDAT", &zlib)?;

    write_chunk(out, b"IEND", &[])
}

/// The raw image data: one filter byte and three colour bytes per pixel, row by row.
fn scanlines(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(height * (1 + 3 * width));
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

/// Append the raw data as zlib stored blocks of at most 65535 bytes.
fn write_stored_blocks(out: &mut Vec<u8>, data: &[u8]) {
    let mut blocks = data.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        let final_block = blocks.peek().is_none();
        out.push(if final_block { 0x01 } else { 0x00 });
        let length = block.len() as u16;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(block);
    }
}

/// Write one PNG chunk: the data length, the type, the data and the CRC-32 of type and data.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    out.write_all(&crc32(kind, data).to_be_bytes())
}

/// The reflected CRC-32 of the chunk type followed by the chunk data.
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

/// The Adler-32 of the whole raw scanline data.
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
