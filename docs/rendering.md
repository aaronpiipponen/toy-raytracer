# Rendering

The program renders one fixed scene with a pinhole camera and writes the result to a file.

![The fixed scene](/docs/images/fixed-scene.png)

## Camera

`Camera` in `src/camera.rs` sits at the origin and looks down the negative z axis.
Its viewport is 2 units high and lies 1 unit in front of the camera.
The width is the height times the image aspect ratio, `width / height`.
`Camera::ray(u, v)` returns the ray through viewport point `(u, v)`, where both
coordinates run from 0 to 1 starting at the lower left.

## Samples per pixel

`render` in `src/main.rs` draws `samples` rays for each pixel.
Each ray is jittered inside its pixel: the horizontal position is
`(column + random) / width` and the vertical position is `(row + random) / height`,
with `row` counted from the bottom.
The pixel colour is the sum of its samples divided by the sample count.
The default sample count is 16.

## The bounce loop

`ray_colour` follows a ray for up to 50 bounces.
It keeps a running throughput colour, starting at white.
On a miss it returns the throughput times the sky colour.
On a hit it multiplies the throughput by the material attenuation and follows the
scattered ray.
An absorbed ray, and a ray still bouncing at the limit of 50, are black.
Hits are searched from `t = 0.001` onward, so a ray does not immediately re-hit
the surface it just left.

## Sky

The sky is one small private function, `background`, called only on a miss.
It blends white at the horizon to `(0.5, 0.7, 1.0)` at the zenith, driven by
the y component of the unit ray direction.

## Reproducibility

All randomness comes from one `Rng` in `src/rng.rs`, seeded once with the fixed
value 42 in `src/main.rs`.
The same generator serves pixel jitter and material scattering, in row order
from the top, column order from the left, sample by sample.
The same options therefore produce the same bytes.

## Fixed scene

`scene` in `src/main.rs` builds the scene in this order: a red-brown diffuse
centre sphere, a light grey diffuse ground sphere, a small grey metal sphere on
the right resting on the ground, a small glass sphere on the left, a teal
diffuse triangle, and a light grey diffuse floor plane tangent to the ground
sphere. Geometry and materials are described in [geometry](/docs/geometry.md)
and [materials](/docs/materials.md).
