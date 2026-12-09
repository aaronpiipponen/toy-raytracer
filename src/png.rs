//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// The largest payload one stored deflate block can carry.
const MAX_BLOCK: usize = 65535;

/// Write an 8-bit RGB PNG with one `IDAT` chunk of stored deflate blocks.
pub fn write_png(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    out.write_all(&SIGNATURE)?;

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &ihdr)?;

    let raw = raw_scanlines(width, height, pixels);
    write_chunk(out, b"IDAT", &zlib_stream(&raw))?;

    write_chunk(out, b"IEND", &[])
}

/// Build the filter byte and the three colour bytes for every pixel, row by row.
fn raw_scanlines(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(height * (1 + 3 * width));
    for row in 0..height {
        raw.push(0);
        for column in 0..width {
            let colour = pixels[row * width + column];
            raw.push(to_byte(colour.x));
            raw.push(to_byte(colour.y));
            raw.push(to_byte(colour.z));
        }
    }
    raw
}

/// Wrap the raw scanline data in a zlib stream of stored deflate blocks.
fn zlib_stream(raw: &[u8]) -> Vec<u8> {
    let mut stream = vec![0x78, 0x01];
    let mut blocks = raw.chunks(MAX_BLOCK).peekable();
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

/// Write one PNG chunk: length, type, data and the CRC-32 of the type and data.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    let crc = crc32(kind.iter().copied().chain(data.iter().copied()));
    out.write_all(&crc.to_be_bytes())
}

/// Return the reflected CRC-32 with polynomial `0xEDB8_8320`.
fn crc32(bytes: impl Iterator<Item = u8>) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    crc ^ 0xffff_ffff
}

/// Return the Adler-32 of the data with modulus 65521.
fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
