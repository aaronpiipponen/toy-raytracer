//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

/// Write an 8-bit RGB PNG from row-major pixels.
///
/// The image is one `IDAT` chunk of zlib-wrapped stored deflate blocks, with no
/// interlace and a filter byte of 0 on every scanline.
pub fn write_png(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    out.write_all(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])?;

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &ihdr)?;

    let raw = scanline_data(width, height, pixels);
    let mut idat = vec![0x78, 0x01];
    write_stored_blocks(&mut idat, &raw);
    idat.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_chunk(out, b"IDAT", &idat)?;

    write_chunk(out, b"IEND", &[])
}

/// The raw image data: a filter byte of 0 then each pixel's RGB bytes per row.
fn scanline_data(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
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

/// Append the data as deflate stored blocks of at most 65535 bytes.
fn write_stored_blocks(out: &mut Vec<u8>, data: &[u8]) {
    let mut offset = 0;
    while offset < data.len() {
        let end = (offset + 65535).min(data.len());
        let block = &data[offset..end];
        out.push(if end == data.len() { 0x01 } else { 0x00 });
        let length = block.len() as u16;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(block);
        offset = end;
    }
}

/// Write one PNG chunk: the length, the type, the data and the CRC-32.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;

    let mut checked = Vec::with_capacity(kind.len() + data.len());
    checked.extend_from_slice(kind);
    checked.extend_from_slice(data);
    out.write_all(&crc32(&checked).to_be_bytes())
}

/// The standard reflected CRC-32 of `data`.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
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

/// The Adler-32 checksum of `data`.
fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
