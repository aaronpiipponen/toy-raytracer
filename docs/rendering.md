# Rendering

A render traces rays from one fixed camera through a fixed scene, averages samples for each pixel, and writes the result as an image.

## Fixed scene

The program builds one scene with five objects.

| Object | Shape | Material |
|---|---|---|
| Red sphere | Center (0, 0, -1), radius 0.5 | Diffuse, albedo (0.7, 0.3, 0.3) |
| Ground sphere | Center (0, -100.5, -1), radius 100 | Diffuse, albedo (0.8, 0.8, 0.8) |
| Metal sphere | Center (0.85, -0.25, -1.3), radius 0.25 | Metal, albedo (0.8, 0.8, 0.8), fuzz 0.3 |
| Glass sphere | Center (-0.9, -0.2, -1), radius 0.3 | Glass, refractive index 1.5 |
| Triangle | Vertices (0.8, 0, -1), (2, 0, -1), (0.8, 1.4, -1) | Diffuse, albedo (0.8, 0.8, 0.8) |

The program defines an infinite plane as another shape. The fixed scene uses the five objects above.

## Camera and sampling

The camera sits at the origin and looks down the negative z axis. Its viewport has a height of 2 and a width of 2 times the image aspect ratio.

Each pixel averages a configurable number of rays. A ray passes through a random point inside the pixel, so the horizontal and vertical positions use `(column + random) / (width - 1)` and `(row + random) / (height - 1)`. Rows render from the top down. One seeded generator supplies every jitter and every material scatter.

## Ray path

The diagram traces one sample from the camera to the output file.

![The render pipeline moves from a camera ray through the nearest scene hit and material scatter, repeats the bounce up to 50 times, then averages the samples and writes a PNG or PPM file.](/docs/assets/diagrams/render-pipeline.svg)

Each ray starts with a white color. It tests the scene for the nearest hit at a distance greater than 0.001. On a hit, the material returns an attenuation and a scattered ray, the color is multiplied by the attenuation, and the scattered ray continues. On a miss, the color is multiplied by the sky gradient and the path ends. A material can absorb the ray, which ends the path as black. A path also ends as black after 50 bounces.

The sky gradient depends on the ray direction. With `t = 0.5 * (unit(direction).y + 1)`, the sky color is `white * (1 - t) + (0.5, 0.7, 1) * t`.

## Materials

### Diffuse

The diffuse material scatters along the surface normal plus a random unit vector. It attenuates by its albedo.

### Metal

The metal material reflects the incoming unit direction about the normal, then adds a random unit vector scaled by the fuzz factor, which is in 0 to 1. A scattered direction with a non-positive dot product with the normal is absorbed. The material attenuates by its albedo.

### Glass

The glass material sets the ratio between the two refractive indices from the face side: 1 divided by the refractive index when the ray enters, and the refractive index when the ray leaves. It reflects when total internal reflection applies or when Schlick's approximation of the Fresnel reflectance exceeds a random value. It refracts otherwise. The attenuation is white.

## Reproducibility

The generator is seeded with 7. Every random choice comes from it, so the same options produce the same pixels and the same file bytes. Rendering is single-threaded.

## Output

Each color channel is clamped to 0 to 1, square-rooted for gamma 2 correction, multiplied by 255.999 and truncated to a byte.

A PNG file holds 8-bit RGB pixels. Each row starts with a zero filter byte. The writer places the scanlines in one IDAT chunk of stored deflate blocks, with a zlib header, an Adler-32 trailer over the raw scanlines, and a CRC-32 for each chunk. The file holds an IHDR chunk, the IDAT chunk and an IEND chunk.

A PPM file is P3 text with a maximum channel value of 255.
