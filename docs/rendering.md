# Rendering

The program renders one fixed scene with antialiased pixel samples and writes the result as PNG or PPM.

## The rendered image

Each output image contains the same fixed scene at the width and height from the command line. The program renders rows from the top row to the bottom row. Each pixel color is the average of the samples for that pixel. The requirements in [Requirements](/docs/requirements.md) state the material, geometry, output, and command line behavior in numbered form.

The scene is fixed in the program. An option changes the image size, the sample count, the output path, or the output format. An option does not change the objects, the materials, or the camera.

## Camera and pixel samples

The camera is a pinhole camera at the origin. The camera looks down the negative z axis. The viewport has height 2 and width equal to 2 times the aspect ratio of width divided by height. The lower left corner of the viewport sits one unit in front of the origin along the negative z axis, offset by half the viewport width and height.

A sample ray starts at the origin and passes through a jittered point inside the pixel. The jitter comes from two random values in the range 0 to 1. The horizontal coordinate is the column plus the first random value, divided by the width. The vertical coordinate is the row plus the second random value, divided by the height. The row index counts from the bottom in the viewport coordinates and the render loop visits rows in descending order, so the first stored row is the top row.

Each pixel receives the configured number of sample rays. The default count is 16 samples per pixel. The pixel color is the sum of the sample colors divided by the sample count.

## Ray color and the sky

### The bounce loop

A ray color evaluation runs a loop with a bounce limit of 50. Each iteration tests the ray against the scene with a hit distance from 0.001 to infinity. A hit distance is the parameter t along the ray.

A scatter result multiplies the accumulated color by the attenuation and continues the loop with the scattered ray. The accumulated color starts at white, with red, green, and blue components of 1. A material that absorbs a ray returns black at once. A ray that exhausts the bounce limit returns black.

A miss ends the loop with the accumulated color multiplied by the sky color for the ray direction. The sky color blends white at the bottom with a blue color of red 0.5, green 0.7, and blue 1.0 at the top. The blend factor is 0.5 times the sum of the unit direction y component and 1.

### Materials

Every object in the scene carries one material. The material decides the scattered ray and the attenuation for a hit.

| Material | Scattered ray | Attenuation |
| --- | --- | --- |
| Diffuse | Normal plus a random unit vector | Albedo |
| Metal | Reflection about the normal plus a random unit vector times the fuzz factor | Albedo |
| Glass | Refraction or reflection by refractive index, Snell law, total internal reflection, and Schlick approximation | White, with components of 1 |

The diffuse material scatters in a random direction around the surface normal. The direction is the hit normal plus a random unit vector, and the attenuation is the albedo.

The metal material reflects the incoming direction about the normal and adds a random unit vector scaled by the fuzz factor. The fuzz factor lies in the range 0 to 1. A scattered direction with a dot product of zero or less against the normal is absorbed and gives a black color for the sample path.

The glass material refracts by the refractive index and reflects on total internal reflection. The choice between refraction and reflection otherwise follows Schlick approximation against a random value. Glass attenuation is white, so color passes through a glass hit without a tint.

## Geometry in the scene

The fixed scene contains five objects. A red diffuse sphere sits at center coordinates (0, 0, minus 1) with radius 0.5 and albedo red 0.7, green 0.3, blue 0.3. A large grey diffuse sphere forms the ground at center coordinates (0, minus 100.5, minus 1) with radius 100 and albedo red 0.8, green 0.8, blue 0.8. A metal sphere sits at center coordinates (0.85, minus 0.25, minus 1.3) with radius 0.25, albedo red 0.8, green 0.8, blue 0.8, and fuzz factor 0.3.

A green diffuse triangle sits behind the metal sphere on the right side of the image. The vertices are (0.3, minus 0.5, minus 2), (1.3, minus 0.5, minus 2), and (0.8, 0.5, minus 2). The albedo is red 0.3, green 0.7, blue 0.3. A glass sphere sits at center coordinates (minus 1, 0, minus 1) with radius 0.5 and refractive index 1.5.

Every hit records the distance t, the hit point, a normal against the ray, a front face flag, texture coordinates u and v in the range 0 to 1, and the material of the object. The normal always points against the incoming ray. The front face flag records the side of the surface that the ray entered.

### Bounding box test order

The scene list tests each object in list order. The test limit for an object is the distance of the nearest hit found so far, or infinity before the first hit. An object with a bounding box receives a bounding box test against the range from 0.001 to the current limit. A bounding box miss skips the object test. A bounding box hit leads to the object test with the same range. An object without a bounding box receives the object test in every case.

## Output formats

### Gamma correction and byte values

Sample averaging happens before byte conversion. Byte conversion applies gamma correction with a square root and scales by 255.999 after clamping each channel to the range 0 to 1. Truncation to an integer gives the byte value in the range 0 to 255. PNG and PPM output share the conversion.

### PNG output

PNG output is an 8-bit RGB image. The file starts with the PNG signature and holds three chunks in order. The IHDR chunk records the width, the height, bit depth 8, color type 2, and zero values for compression, filtering, and interlace. One IDAT chunk holds the zlib data. The IEND chunk is empty and ends the file.

The zlib data starts with the bytes 0x78 and 0x01. The scanline data follows in stored deflate blocks of at most 65535 bytes each. Each block carries a header byte of 0x00 or 0x01 for the final block, a little endian length, the complement of the length, and the block bytes. The Adler-32 checksum of the scanline data ends the zlib data in big endian order. Each chunk carries a CRC-32 checksum over the chunk type and data. Each scanline starts with a filter byte of 0 and then holds red, green, and blue bytes for each pixel in row order.

Stored blocks carry the scanline bytes without compression. A PNG file from the program is larger than a PNG file from a compressing writer at the same dimensions.

### PPM output

PPM output is plain text in the P3 format. The header lines record P3, then width and height, then the maximum value 255. One line per pixel follows in row order. Each line holds the red, green, and blue byte values separated by spaces.

## Command line

| Option | Value | Default |
| --- | --- | --- |
| `--width` | Pixel count, minimum 2 | 400 |
| `--height` | Pixel count, minimum 2 | 200 |
| `--samples` | Sample count per pixel, minimum 1 | 16 |
| `--output` | Output file path | `render.png` |
| `--format` | `png` or `ppm` | Format from the output extension |

The format comes from the output file extension when no explicit format is present. An explicit `--format` value wins over the extension. The extensions `png` and `ppm` select the matching writer. An output path with an extension outside the pair and no explicit format is an error.

Option parsing rejects an unknown argument, a missing value, an unparsable value, a width or height under 2, a sample count under 1, and a format value outside `png` and `ppm`. A rejection prints an error line and a usage line to standard error. The exit code for a rejection is 2. A write error during encoding or file writing prints an error line to standard error and exits with code 1. A successful run exits with code 0.

## Progress and reproducibility

After each finished row, the program writes a progress line to standard error in the form N / height rows, where N counts finished rows from 1 to the height. A carriage return precedes the count and the line flushes at once. A newline ends the progress output after the final row.

All random values come from one generator seeded with the fixed seed 7 at the start of a render. The generator state and the fixed scene and options determine every jitter value and scatter draw in order. The same options give the same bytes. A different sample count changes the random draw sequence after the first pixel and changes the averaging.

The pipeline diagram shows the path from a camera ray to the output file.
![A camera ray passes through the scene list test and the hit record to material scatter, then to a scattered ray or the sky color, attenuation, sample averaging with gamma correction, PNG or PPM bytes, and the output file.](/docs/diagrams/render-pipeline.svg)
