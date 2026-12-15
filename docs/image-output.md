# Image output

Images are written as PPM or PNG files, with no external crate.

## Channel conversion

`to_byte` in `src/main.rs` converts one colour channel to a byte.
It clamps the channel to 0..=1, applies gamma 2 by taking the square root, and
scales by 255.999, truncating to a whole byte.
It is `pub(crate)` so the PNG writer uses the same conversion as the PPM writer.

## PPM

`write_ppm` writes an ASCII PPM: a `P3` header, the width and height, a maximum
value of 255, then one line per pixel in the form `r g b`, row by row from the
top.

## PNG layout

`write_png` in `src/png.rs` writes a PNG with this layout:

1. The eight signature bytes.
2. One `IHDR` chunk: width and height as big-endian `u32`, bit depth 8, colour
   type 2, and zero compression, filter and interlace bytes.
3. One `IDAT` chunk holding a zlib stream: the header `0x78 0x01`, stored
   (uncompressed) deflate blocks of at most 65535 bytes each — a header byte
   (`0x00`, or `0x01` for the final block), the block length and its one's
   complement as little-endian `u16`, then the bytes — and finally the
   big-endian Adler-32 of the raw scanline data.
4. One empty `IEND` chunk.

The raw scanline data is one filter byte `0` per row followed by three bytes
per pixel, row by row from the top.
Every chunk stores its data length as a big-endian `u32`, the four type bytes,
the data, and the big-endian CRC-32 of the type bytes and data.
CRC-32 is the standard reflected algorithm with polynomial `0xEDB8_8320`,
initial value `0xFFFF_FFFF` and final XOR `0xFFFF_FFFF`.
Adler-32 uses modulus 65521.
There is no real compression; stored blocks carry the scanlines unchanged.
