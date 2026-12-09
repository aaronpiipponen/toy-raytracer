//! A PNG writer that stores scanlines in uncompressed deflate blocks.

use std::io::{self, Write};

use crate::to_byte;
use crate::vec3::Colour;

/// The eight bytes that begin every PNG file.
const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// The largest payload a stored deflate block can carry.
const MAX_BLOCK: usize = 65535;

/// Write `pixels` as an 8-bit RGB PNG with one IDAT chunk of stored deflate blocks.
///
/// `pixels` holds `width * height` colours row by row from the top.
pub fn write_png(
    out: &mut impl Write,
    width: usize,
    height: usize,
    pixels: &[Colour],
) -> io::Result<()> {
    let raw = scanlines(width, height, pixels);

    out.write_all(&SIGNATURE)?;

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(out, b"IHDR", &ihdr)?;

    write_chunk(out, b"IDAT", &zlib_stream(&raw))?;
    write_chunk(out, b"IEND", &[])?;
    Ok(())
}

/// Return the filter byte and colour bytes of every scanline, row by row from the top.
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

/// Wrap `raw` in a zlib stream made of stored deflate blocks and its Adler-32 trailer.
fn zlib_stream(raw: &[u8]) -> Vec<u8> {
    let blocks = raw.len().div_ceil(MAX_BLOCK).max(1);
    let mut zlib = Vec::with_capacity(raw.len() + blocks * 5 + 6);
    zlib.extend_from_slice(&[0x78, 0x01]);

    let mut offset = 0;
    loop {
        let length = (raw.len() - offset).min(MAX_BLOCK);
        let final_block = offset + length == raw.len();
        zlib.push(u8::from(final_block));

        let length = length as u16;
        zlib.extend_from_slice(&length.to_le_bytes());
        zlib.extend_from_slice(&(!length).to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + length as usize]);

        offset += length as usize;
        if final_block {
            break;
        }
    }

    zlib.extend_from_slice(&adler32(raw).to_be_bytes());
    zlib
}

/// Write one chunk: its data length, the type, the data and the CRC-32 over type and data.
fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    out.write_all(&crc32(&[kind, data]).to_be_bytes())?;
    Ok(())
}

/// Compute the reflected CRC-32 of the concatenated `parts`, with the PNG polynomial.
fn crc32(parts: &[&[u8]]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for part in parts {
        for &byte in *part {
            crc ^= byte as u32;
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

/// Compute the Adler-32 checksum of `bytes`, with modulus 65521.
fn adler32(bytes: &[u8]) -> u32 {
    const MODULUS: u32 = 65521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in bytes {
        a = (a + byte as u32) % MODULUS;
        b = (b + a) % MODULUS;
    }
    (b << 16) | a
}
