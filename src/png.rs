//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// Write the pixels as an 8-bit RGB PNG with one IDAT chunk of stored deflate blocks.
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
    ihdr.push(8);
    ihdr.push(2);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_chunk(out, b"IHDR", &ihdr)?;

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

    let mut idat = Vec::new();
    idat.extend_from_slice(&[0x78, 0x01]);
    let mut start = 0;
    while start < raw.len() {
        let length = (raw.len() - start).min(65_535);
        let final_block = start + length == raw.len();
        idat.push(if final_block { 0x01 } else { 0x00 });
        idat.extend_from_slice(&(length as u16).to_le_bytes());
        idat.extend_from_slice(&(!(length as u16)).to_le_bytes());
        idat.extend_from_slice(&raw[start..start + length]);
        start += length;
    }
    idat.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_chunk(out, b"IDAT", &idat)?;

    write_chunk(out, b"IEND", &[])?;
    Ok(())
}

/// Write one chunk as its length, type, data and trailing CRC-32, all big-endian.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    out.write_all(&chunk_crc(kind, data).to_be_bytes())
}

/// Compute the standard reflected CRC-32 of the chunk type followed by its data.
fn chunk_crc(kind: &[u8], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in kind.iter().chain(data.iter()) {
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

/// Compute the Adler-32 of the raw scanline data, as the zlib trailer.
fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}
