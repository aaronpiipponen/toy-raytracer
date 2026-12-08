//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

/// The eight signature bytes that open every PNG file.
const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// A stored deflate block carries at most this many bytes.
const MAX_STORED_BLOCK: usize = 65535;

/// Write an 8-bit RGB PNG image of `width` by `height` colours to `out`.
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
    ihdr.push(8); // Bit depth.
    ihdr.push(2); // Colour type 2: truecolour RGB.
    ihdr.push(0); // Compression method 0.
    ihdr.push(0); // Filter method 0.
    ihdr.push(0); // Interlace method 0.
    write_chunk(out, b"IHDR", &ihdr)?;

    let raw = scanline_data(width, height, pixels);
    write_chunk(out, b"IDAT", &zlib_stream(&raw))?;
    write_chunk(out, b"IEND", &[])?;
    Ok(())
}

/// Build the filtered scanlines: a filter byte of 0 then three colour bytes per pixel, row by row.
fn scanline_data(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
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

/// Wrap the raw scanlines in a zlib stream of stored deflate blocks and an Adler-32 trailer.
fn zlib_stream(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut blocks = raw.chunks(MAX_STORED_BLOCK).peekable();
    while let Some(block) = blocks.next() {
        let final_block = blocks.peek().is_none();
        out.push(if final_block { 0x01 } else { 0x00 });
        let length = block.len() as u16;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// Write one PNG chunk: the data length, the type, the data and the CRC-32 of type and data.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    out.write_all(&crc32(kind, data).to_be_bytes())?;
    Ok(())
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
