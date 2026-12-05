# Image output

How a colour becomes bytes and how those bytes become a PPM or PNG file.

## From colour to bytes

A pixel is a `Colour`, which is a `Vec3` with red, green and blue in 0..=1. `to_byte` in
`src/main.rs` clamps a channel, takes its square root (gamma 2), multiplies by 255.999 and truncates
to `u8`. Both writers use it, so the same scene produces the same channel values in either format.

## PPM

`write_ppm` writes a plain-text P3 image: the header `P3`, the width and height, the maximum value
255, then one `R G B` line per pixel in row order from the top. The file has no compression.

## PNG

`write_png` in `src/png.rs` writes a valid PNG with no external crate:

- The eight signature bytes `89 50 4E 47 0D 0A 1A 0A`.
- One `IHDR` chunk: width and height as big-endian `u32`, bit depth 8, colour type 2, and zero
  compression, filter and interlace bytes.
- One `IDAT` chunk holding a zlib stream.
- One `IEND` chunk with empty data.

## The zlib stream

The stream starts with the header bytes `0x78 0x01`. The payload is stored, uncompressed, in deflate
blocks of at most 65535 bytes. Each block is:

- one header byte, `0x00` for a non-final block or `0x01` for the final one;
- the block length as a little-endian `u16`;
- the one's complement of that length as a little-endian `u16`;
- the block bytes.

After the blocks come the big-endian Adler-32 of the raw scanline data, using modulus 65521.

The raw scanline data is one filter byte `0` per row followed by three bytes per pixel, in row order
from the top. No PNG row filter is applied.

## Chunk framing

Every chunk is its data length as a big-endian `u32`, four type bytes, the data, then the big-endian
CRC-32 of the type bytes followed by the data. The writer uses the standard reflected CRC-32 with
polynomial `0xEDB8_8320`, initial value `0xFFFF_FFFF` and final XOR `0xFFFF_FFFF`.

Because the deflate blocks are stored rather than compressed, PNG files from this program are often
larger than they would be with a real compressor. They are still valid PNG images.
