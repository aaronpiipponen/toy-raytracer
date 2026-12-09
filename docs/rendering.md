# Rendering model

This page describes how the raytracer turns command-line options into pixel colors and image bytes.

## Pipeline

The command line sets the image size, the sample count, the output path and the format. Each sample starts from the camera, finds the nearest scene hit, scatters through materials, and ends at the sky or at the bounce limit. The renderer averages the samples of a pixel, applies gamma conversion, and writes PNG or PPM bytes.

![Command line settings produce camera rays that trace scene hits and material scatters, with the sky taken on a miss. Averaged pixel colors pass through gamma conversion to a PNG or PPM writer.](/docs/diagrams/render-pipeline.svg)

The [requirements](/docs/requirements.md) list the guarantees the renderer provides. The [code architecture](/docs/architecture.md) page maps each stage to its module.

## Camera and sampling

The camera is a pinhole at the origin, looking down the negative z axis. Its viewport has height two and width equal to the image aspect ratio times two. The aspect ratio is the width divided by the height, so a wider image has a wider viewport.

Each pixel takes a fixed number of samples. Every sample casts a ray from the origin through a random point inside the pixel, drawn from the seeded generator, and the renderer averages the resulting colors. Rows are rendered from the top of the image to the bottom.

## Path tracing and bounces

A sample starts with white throughput. For each of up to 50 bounces, the ray tests the scene. On a hit, the material returns an attenuation and a scattered ray. The renderer multiplies the throughput by the attenuation and continues with the scattered ray.

The path ends in one of three ways:

- On a miss, the renderer multiplies the throughput by the sky color.
- At the 50-bounce limit, the sample is black.
- A material that absorbs the ray makes the sample black.

A hit counts only at a distance above 0.001 from the ray origin.

## Materials

Every shape carries one material. A material returns the attenuation and the scattered direction, or reports that it absorbed the ray.

| Material | Scatter | Attenuation |
| --- | --- | --- |
| Diffuse | The surface normal plus a random unit vector | The albedo |
| Metal | The reflection about the normal plus a random offset scaled by the fuzz factor | The albedo |
| Glass | Refraction by Snell's law, with reflection at total internal reflection or by Schlick's approximation | White |

A metal fuzz factor of 0 gives a mirror reflection, and a factor of 1 scales the random offset by its full length. A metal scattered direction that points into the surface absorbs the ray.

Glass divides 1 by its refractive index when the ray enters the surface and multiplies by the index when the ray leaves. It reflects the ray at total internal reflection. Otherwise Schlick's approximation chooses between reflection and refraction. Glass never absorbs the ray.

## Scene and bounds

The fixed scene holds four spheres and one triangle. The center sphere and the ground sphere are diffuse, one sphere is metal, and one sphere is glass. The triangle is diffuse.

Every shape reports an axis-aligned bounding box, except the infinite plane, which reports none. The scene list tests an object's box before the object itself and skips the object when the box is missed. The list also narrows the maximum distance to the nearest hit found so far. A plane is always tested because it has no box.

Each hit records the distance, the point, the normal facing against the ray, the face side, the material, and texture coordinates in the range 0 to 1. Spheres map the coordinates by latitude and longitude, planes by the hit point along two axes modulo 1, and triangles by their barycentric coordinates.

## Sky and background

On a miss, the renderer multiplies the throughput by the sky gradient. The gradient maps the unit direction's y value to a blend factor of `0.5 * (y + 1)`. The color blends linearly from white at the bottom to `(0.5, 0.7, 1.0)` at the top, so downward rays are white and upward rays are blue.

## Gamma and image output

Each color channel is clamped to the range 0 to 1, square-rooted for gamma 2 correction, multiplied by 255.999, and truncated to an 8-bit integer.

The PNG writer emits the 8-byte PNG signature, one IHDR chunk, one IDAT chunk, and one IEND chunk. The IHDR records 8-bit RGB color with no interlacing. The IDAT holds a zlib stream made of stored, uncompressed deflate blocks and an Adler-32 trailer. Every chunk carries a CRC-32 checksum.

PPM output uses the P3 format. The writer emits the magic `P3`, the width and height, the maximum value 255, and one red, green and blue triple per pixel.

## Reproducibility

All randomness comes from one seeded generator, and the seed is the constant 7. A render with the same options produces the same pixels.
