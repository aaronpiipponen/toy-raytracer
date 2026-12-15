//! PNG output with stored (uncompressed) deflate blocks and no external crate.

use crate::vec3::Colour;
use std::io::{self, Write};

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Writes `pixels` (row by row from the top, `width` per row) as a PNG image.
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
    ihdr.push(8); // bit depth
    ihdr.push(2); // colour type: truecolour with alpha absent
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    write_chunk(out, b"IHDR", &ihdr)?;

    let mut raw = Vec::with_capacity(height * (1 + 3 * width));
    for row in pixels.chunks(width) {
        raw.push(0);
        for pixel in row {
            raw.push(crate::to_byte(pixel.x));
            raw.push(crate::to_byte(pixel.y));
            raw.push(crate::to_byte(pixel.z));
        }
    }
    let mut idat = Vec::with_capacity(raw.len() + 6 + 5 * (raw.len() / 65535 + 1));
    idat.extend_from_slice(&[0x78, 0x01]);
    if raw.is_empty() {
        idat.push(0x01);
        idat.extend_from_slice(&0u16.to_le_bytes());
        idat.extend_from_slice(&(!0u16).to_le_bytes());
    }
    for (index, block) in raw.chunks(65535).enumerate() {
        let is_final = (index + 1) * 65535 >= raw.len();
        idat.push(if is_final { 0x01 } else { 0x00 });
        let len = block.len() as u16;
        idat.extend_from_slice(&len.to_le_bytes());
        idat.extend_from_slice(&(!len).to_le_bytes());
        idat.extend_from_slice(block);
    }
    idat.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_chunk(out, b"IDAT", &idat)?;
    write_chunk(out, b"IEND", &[])
}

fn write_chunk(out: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(kind)?;
    out.write_all(data)?;
    let mut crc_data = Vec::with_capacity(4 + data.len());
    crc_data.extend_from_slice(kind);
    crc_data.extend_from_slice(data);
    out.write_all(&crc32(&crc_data).to_be_bytes())
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MODULUS: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + u32::from(byte)) % MODULUS;
        b = (b + a) % MODULUS;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::Vec3;

    #[test]
    fn a_png_starts_with_the_signature_and_an_ihdr_chunk() {
        let pixels = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        let mut out = Vec::new();
        write_png(&mut out, 2, 1, &pixels).expect("writes");
        assert_eq!(&out[..8], &SIGNATURE);
        assert_eq!(&out[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(out[16..20].try_into().unwrap()), 2);
        assert_eq!(u32::from_be_bytes(out[20..24].try_into().unwrap()), 1);
    }

    #[test]
    fn the_crc_of_iend_is_the_standard_value() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }
}
