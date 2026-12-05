# Rendering

How the camera, the samples and the bounce loop turn the fixed scene into pixels.

## Camera

`Camera::new` builds a pinhole camera at the origin looking down the negative z axis. Its viewport
has a height of 2 and a width of `2 * aspect_ratio`, where the aspect ratio is `width / height`. The
viewport sits one unit in front of the origin, so `Camera::ray(u, v)` with `u` and `v` in 0..=1 from
the lower left returns a ray from the origin through that viewport point.

## Samples per pixel

`render` walks the rows from the top of the image to the bottom and pushes pixels in that same
top-to-bottom order. Each pixel takes `samples` rays. For each ray it picks

```text
u = (column + rng) / width
v = (row + rng) / height
```

where each `rng` is a fresh value in 0..1 from the seeded generator. The random offset is inside the
pixel, so the pixel averages a small area rather than one point. The colours are summed and divided
by the sample count. The default count is 16 and `--samples` selects another.

## Bounce loop

`ray_colour` starts with a white running colour and the camera ray. At each of up to 50 bounces it
asks the scene for the nearest hit:

- A miss multiplies the running colour by the sky and returns it.
- A hit multiplies the running colour by the material's attenuation, replaces the ray with the
  scattered ray and continues.
- A material that absorbs the ray returns black.
- A ray still bouncing after 50 bounces returns black.

## Sky

The sky is a private function in `src/main.rs`. It maps the unit direction's y from -1..1 to 0..1 and
blends white at the bottom with light blue `(0.5, 0.7, 1.0)` at the top. Only a miss uses it.

## Gamma and bytes

`to_byte` clamps a channel to 0..=1, takes its square root (gamma 2) and scales by 255.999 before
truncating to `u8`. The PPM writer and the PNG writer share this conversion.

## Determinism

The whole render uses one `Rng` seeded with `0x5EED_1234_5678_9ABC` in `src/main.rs`. The generator
is xorshift64* in `src/rng.rs`. The scene, camera and sample order are fixed, so the same width,
height and sample count produce the same image bytes on every run. Different options consume the
generator differently, so they are not expected to match each other.
