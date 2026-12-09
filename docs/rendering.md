# How a render works

A render traces jittered sample rays from a camera through a fixed scene and writes each pixel's average color.

## Camera and sampling

The camera is a pinhole at the origin looking down the negative z axis. Its viewport is a rectangle one unit in front of the camera, with height 2 and width equal to 2 times the image aspect ratio.

Each pixel averages `samples` rays. Each ray passes through a random point inside its pixel: the horizontal coordinate is `(column + random) / width` and the vertical coordinate is `(row + random) / height`, with `random` in 0..1. Rows render from the top of the image. The average is a color in 0..1 per channel.

Output applies gamma 2 correction to every channel with `255.999 * sqrt(clamp(channel, 0, 1))` and truncates the result to an 8-bit value.

## One ray's color

Accumulated attenuation starts at white, `(1, 1, 1)`. Each bounce finds the nearest hit with `t` in `0.001..infinity`. A miss returns the accumulated attenuation times the sky gradient. A material that does not scatter returns black. A scattered ray multiplies the accumulated attenuation by the material's attenuation and continues. A ray that scatters on all 50 bounces returns black.

The diagram shows the path of one camera ray through these stages.

![One camera ray enters the scene list. A miss returns the sky gradient, and a hit scatters by the material and repeats up to the bounce limit. The accumulated attenuation is averaged per pixel, corrected for gamma, and written as a PNG or PPM image.](/docs/assets/diagrams/render-pipeline.svg)

## Sky gradient

For a ray direction `d`, the gradient uses `t = 0.5 * (unit(d).y + 1)`, then:

```text
color = (1, 1, 1) * (1 - t) + (0.5, 0.7, 1.0) * t
```

The top of the sky is blue `(0.5, 0.7, 1.0)` and the bottom is white.

## Materials

Every material returns the attenuation and the scattered ray, or nothing when the surface absorbs the ray.

### Diffuse

The scattered direction is the hit normal plus a random unit vector. The attenuation is the material's albedo.

### Metal

The reflected direction is the unit incoming direction reflected about the normal, where `reflect(v, n) = v - n * (2 * v dot n)`. A random unit vector scaled by the fuzz factor is added to it. The fuzz factor is in 0..=1. When the result points into the surface, the material absorbs the ray. Otherwise the attenuation is the albedo.

### Glass

The refraction ratio is `1 / index` on the front face and `index` on the back face. The cosine is the dot product of the reversed unit direction and the normal, limited to at most 1. Total internal reflection occurs when the refraction ratio times the sine of that angle exceeds 1.

The material reflects when total internal reflection occurs, and otherwise when the Schlick value exceeds a random number in 0..1. Schlick's approximation uses `r0 = ((1 - ratio) / (1 + ratio))^2` and returns `r0 + (1 - r0) * (1 - cosine)^3`. In every other case the ray refracts by Snell's law. The attenuation is white.

## Shapes and hits

Each shape returns its nearest hit with `t` in the requested range, or nothing.

### Sphere

The intersection solves the quadratic equation for the ray and sphere:

```text
oc = origin - center
a = direction dot direction
half_b = oc dot direction
c = oc dot oc - radius^2
discriminant = half_b^2 - a * c
t = (-half_b - sqrt(discriminant)) / a
```

A negative discriminant misses. When a root lies outside the range, the other root is tried, and a second root outside the range misses. The texture coordinate `u` comes from the longitude and `v` from the latitude.

### Plane

A plane is infinite and is defined by a point and a normal. The denominator is `direction dot normal`. A zero denominator misses. The distance is `((point - origin) dot normal) / denominator`.

The texture axes use the x axis as a reference when the normal's x component is below 0.9 in absolute value, and the y axis otherwise. Both axes are unit cross products with the normal. The coordinates are the hit offset along each axis, wrapped into 0..1 with `rem_euclid(1.0)`.

### Triangle

A triangle uses the Moller-Trumbore test. A determinant magnitude below `1e-9` means the ray lies in the triangle's plane and misses. The first barycentric coordinate must lie in 0..=1, and the second must be at least 0 with the sum at most 1. The distance must lie in the requested range. The normal is the unit cross product of the two edges.

Every hit records the distance, the point, the normal, the face side, the texture coordinates and the material. The face side is true when the ray direction points against the outward normal. The recorded normal always points against the ray.

## Bounding boxes

The scene list tests a ray against an object's bounding box before the object. A box miss skips the object. The box test uses the nearest hit found so far as its upper limit. An object without a box, such as an infinite plane, is always tested. Spheres and triangles report a box around their extent.

## Reproducibility

All randomness comes from an xorshift64* generator seeded with 7. Every sample consumes random numbers in a fixed order, so the same options produce the same bytes.

## Output formats

A PNG image is 8-bit RGB. It holds an `IHDR` chunk, one `IDAT` chunk and an `IEND` chunk. The `IDAT` data is a zlib stream of stored, uncompressed deflate blocks, with a CRC-32 for every chunk and an Adler-32 trailer. A PPM image is ASCII `P3` with maximum value 255. Both formats write the same 8-bit channel values.

## The fixed scene

| Object | Geometry | Material |
| --- | --- | --- |
| Sphere | Center `(0, 0, -1)`, radius `0.5` | Diffuse, albedo `(0.7, 0.3, 0.3)` |
| Sphere | Center `(0, -100.5, -1)`, radius `100` | Diffuse, albedo `(0.8, 0.8, 0.8)` |
| Sphere | Center `(0.85, -0.25, -1.3)`, radius `0.25` | Metal, albedo `(0.8, 0.8, 0.8)`, fuzz `0.3` |
| Sphere | Center `(-0.85, -0.25, -1.3)`, radius `0.25` | Glass, refraction index `1.5` |
| Triangle | Vertices `(-1.6, -0.4, -1)`, `(-0.8, -0.4, -1)`, `(-1.2, 0.4, -1)` | Diffuse, albedo `(0.2, 0.4, 0.8)` |

The modules, data structures and exact formulas in the source are described in [Program structure](/docs/architecture.md).
