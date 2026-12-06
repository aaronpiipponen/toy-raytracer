//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

/// Write the pixels as an 8-bit RGB PNG with one uncompressed `IDAT` chunk.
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
    // Bit depth 8, truecolour RGB, deflate compression, adaptive filtering, no interlace.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &header)?;

    let raw = scanlines(width, height, pixels);
    write_chunk(out, b"IDAT", &zlib_stream(&raw))?;

    write_chunk(out, b"IEND", &[])?;
    Ok(())
}

/// The filtered scanlines: a filter byte of 0 and three colour bytes per pixel, row by row.
fn scanlines(width: usize, height: usize, pixels: &[Colour]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(height * (1 + width * 3));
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

/// Wrap the raw scanlines in a zlib stream of stored deflate blocks with an Adler-32 trailer.
fn zlib_stream(raw: &[u8]) -> Vec<u8> {
    // The zlib header: deflate compression with no preset dictionary.
    let mut stream = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        let is_final = blocks.peek().is_none();
        stream.push(if is_final { 0x01 } else { 0x00 });
        let length = block.len() as u16;
        stream.extend_from_slice(&length.to_le_bytes());
        stream.extend_from_slice(&(!length).to_le_bytes());
        stream.extend_from_slice(block);
    }
    stream.extend_from_slice(&adler32(raw).to_be_bytes());
    stream
}

/// Frame one chunk: its data length, type, data and the CRC-32 of the type and data.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;

    let mut checked = Vec::with_capacity(kind.len() + data.len());
    checked.extend_from_slice(kind);
    checked.extend_from_slice(data);
    out.write_all(&crc32(&checked).to_be_bytes())?;
    Ok(())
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
