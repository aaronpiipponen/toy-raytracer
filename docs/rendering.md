# Rendering

The renderer turns one fixed scene into pixel colours and image files, from the camera ray to the PNG and PPM writers.

## Render pipeline

A camera ray enters the scene list once for each jittered pixel sample. The scene list tests bounding boxes, selects the nearest hit and hands it to the material, which returns an attenuation and a scattered ray. The bounce loop repeats that path until a ray misses or reaches the bounce limit, and the pixel writes the average of its samples to the output file.

![One pixel sample moves from the camera ray through the scene list, hit record and material scatter into the bounce loop, then the averaged pixel is written as PNG or PPM, and a ray that misses the scene returns the sky gradient to the pixel average.](/docs/diagrams/render-pipeline.svg)

## Camera and sampling

The camera is a pinhole at the origin of world space. It looks down the negative z axis at a viewport plane one unit in front of the origin. The viewport has a height of 2 and a width of twice the image's aspect ratio, where the aspect ratio is the image width divided by the image height.

A viewport point `(u, v)` maps to the ray direction `lower_left + u * horizontal + v * vertical`, with both coordinates in the range 0 to 1 measured from the lower left. The direction is not normalized.

The renderer walks the rows from the top of the image to the bottom. Each pixel takes `--samples` samples. For sample `n`, the offsets come from two draws of the seeded generator, so the point lands at a random position inside the pixel rather than at its center.

```text
u = (column + random) / width
v = (row + random) / height
```

The pixel colour is the sum of its sample colours divided by the sample count.

## Scene traversal

The scene is a `HittableList` that holds the objects in insertion order. Its hit test walks the objects and records the nearest hit found so far. Before it tests an object that reports a bounding box, it tests the ray against that box with the nearest distance found so far as the upper limit. An object whose box the ray misses is skipped.

```rust
let limit = nearest.as_ref().map_or(t_max, |hit| hit.t);
if let Some(bounds) = object.bounding_box() {
    if !bounds.hit(ray, t_min, limit) {
        continue;
    }
}
```

A sphere reports the cube that encloses it. A triangle reports the box around its three vertices. An infinite plane and the scene list itself report no box, so both are tested for every ray.

Every hit test in the bounce loop uses a lower limit of `0.001`, which moves the ray origin off the surface it left and prevents a surface from hitting itself.

## The hit record

Every hit returns a `HitRecord`. The structure carries the values the material and the renderer need.

| Field | Meaning |
|---|---|
| `t` | The distance along the ray to the hit point |
| `point` | The world-space point where the ray meets the surface |
| `normal` | The surface normal, flipped to face against the incoming ray |
| `front_face` | Whether the ray hit the outward side of the surface |
| `u`, `v` | Texture coordinates in the range 0 to 1 |
| `material` | A shared reference to the surface material |

The record computes `front_face` from the sign of the dot product between the ray direction and the outward normal. The stored normal is the outward normal when the ray hits the front face and its negation when the ray hits the back face, so `normal` always points against the ray.

Texture coordinates depend on the shape. A sphere derives them from latitude and longitude, a plane takes the hit point's position along two axes in the plane modulo 1, and a triangle passes its barycentric coordinates.

## Materials

A material implements one method, which returns the attenuation and the scattered ray, or `None` when the ray is absorbed.

| Material | Attenuation | Scattered direction | Absorbed when |
|---|---|---|---|
| `Lambertian` | Its albedo | Normal plus a random unit vector | Never |
| `Metal` | Its albedo | Reflection about the normal plus a random unit vector times the fuzz factor | The scattered direction points into the surface |
| `Dielectric` | White | Refraction or reflection, chosen by Snell's law and Schlick's approximation | Never |

### Lambertian

The Lambertian material uses the albedo it was built with. It scatters along `normal + random_unit_vector(rng)` and always returns a ray. The scene uses it for the red sphere, the grey ground sphere and the green triangle.

### Metal

The metal material reflects the unit ray direction about the normal.

```text
reflected = direction - normal * 2 * dot(direction, normal)
scattered = reflected + random_unit_vector(rng) * fuzz
```

The fuzz factor is in the range 0 to 1. A scattered direction whose dot product with the normal is zero or less points into the surface, and the material returns `None`. The scene uses a fuzz of 0.3 on the metal sphere.

### Dielectric

The dielectric material chooses how a ray crosses the surface. When the ray hits the front face, the refraction ratio is `1 / refractive_index`. When the ray hits the back face, the ratio is the refractive index itself. The scene uses a refractive index of 1.5.

```text
cos_theta = min(dot(-unit_direction, normal), 1)
sin_theta = sqrt(1 - cos_theta * cos_theta)
cannot_refract = refraction_ratio * sin_theta > 1
```

The ray reflects when refraction is impossible, or when the value from Schlick's approximation is greater than a random draw in the range 0 to 1. Otherwise it refracts.

```text
r0 = ((1 - ratio) / (1 + ratio))^2
schlick = r0 + (1 - r0) * (1 - cos_theta)^5
```

Refraction applies Snell's law in this form.

```text
perpendicular = (unit_direction + normal * cos_theta) * ratio
parallel = -normal * sqrt(1 - dot(perpendicular, perpendicular))
refracted = perpendicular + parallel
```

The material returns attenuation `(1, 1, 1)`, the identity attenuation.

### Random unit vectors

The material helpers draw a point in the cube from -1 to 1 on each axis until its squared length is above `1e-12` and at most 1. The unit vector of that point is the random direction. Rejection sampling places every direction on the unit sphere.

## Sky and the bounce loop

A ray that hits nothing returns the sky gradient. The gradient blends white at the bottom of the world with the colour `(0.5, 0.7, 1.0)` at the top.

```text
t = 0.5 * (unit(direction).y + 1)
colour = white * (1 - t) + (0.5, 0.7, 1.0) * t
```

The bounce loop starts with a white attenuation and runs at most 50 times. On a hit it multiplies the accumulated attenuation by the material attenuation and continues along the scattered ray. On a miss it returns the accumulated attenuation times the sky colour. When a material absorbs the ray, the loop returns black at once. When the loop uses all 50 bounces without returning, it returns black.

## Output encoding

Each channel is a floating-point value that the writer clamps to the range 0 to 1. The function `to_byte` in `src/main.rs` applies gamma 2 correction with the square root, multiplies the result by 255.999, and turns the whole part into one byte.

```rust
(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8
```

The PNG and PPM writers share this conversion, so both formats encode the same channel values for the same pixel.

## PNG structure

The PNG writer emits a complete PNG file without an external crate.

| Part | Content |
|---|---|
| Signature | The eight standard PNG bytes |
| `IHDR` | Width and height as big-endian 32-bit values, then bit depth 8, colour type 2, compression 0, filter 0, interlace 0 |
| `IDAT` | One chunk holding the zlib stream |
| `IEND` | An empty end chunk |

Every chunk stores its data length as a big-endian 32-bit value, then the four-byte chunk type, the data, and a big-endian CRC-32 over the type and the data. The CRC uses the reflected polynomial `0xEDB88320`.

The `IDAT` payload starts with the zlib header bytes `0x78 0x01`. Deflate stored blocks follow, each with a one-byte header, a 16-bit little-endian length, the complement of that length, and at most 65535 bytes of data. The final block sets the last-block bit. A big-endian Adler-32 of the raw data closes the stream.

The raw data holds every scanline as one filter byte of 0 and then three bytes per pixel in row order.

## PPM output

The PPM writer emits a P3 image. The header holds the magic `P3`, the width and height, and the maximum value 255. Each pixel then appears as three decimal channel values on its own line, in row order. The text uses the same gamma 2 conversion as the PNG writer.

## Command line

The binary parses its arguments into one set of settings. Every numeric value is a whole number.

| Option | Default | Validation |
|---|---|---|
| `--width <pixels>` | 400 | Whole number of at least 2 |
| `--height <pixels>` | 200 | Whole number of at least 2 |
| `--samples <count>` | 16 | Whole number of at least 1 |
| `--output <path>` | `render.png` | A file path to write |
| `--format png\|ppm` | The output extension | `png` or `ppm` |

An explicit `--format` overrides the extension of the output path. Without one, the extension must be `png` or `ppm`. A missing value, an unknown option, an unparsable number, a value below its minimum, an unknown format or an extension that names neither format prints an error and the usage line to standard error, exits with status 2, and writes no image.

A failure while rendering or writing prints an error and exits with status 1. The program writes one progress line to standard error per finished row, as a carriage return, the percentage of rows done, and a percent sign. A newline ends the last line.

## Reproducibility

The generator is the xorshift64* algorithm in `src/rng.rs`. A render creates one generator from the seed 7 and draws from it in a fixed order. The order follows the row and column loop and, inside a sample, the draws of the scatter functions.

Each step mixes the 64-bit state with shifts of 12, 25 and 27 and multiplies by `0x2545F4914F6CDD1D`. A float draw takes the top 53 bits and divides by 2 to the power 53.

```text
state ^= state >> 12
state ^= state << 25
state ^= state >> 27
next = state * 0x2545F4914F6CDD1D
```

The same options produce the same image bytes. The unit test `rendering_twice_with_the_same_seed_gives_the_same_pixels` renders the same scene twice and compares the pixels, and the command-line test `writes_a_png_whose_pixels_match_the_ppm_render` confirms that both writers hold the same values.
