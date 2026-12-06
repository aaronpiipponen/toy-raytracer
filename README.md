# toy-raytracer

![toy-raytracer logo](docs/brand/logo.svg)

A small, dependency-free Rust raytracer that renders one fixed scene to a PNG or PPM image.

## Contents

- [What it is](#what-it-is)
- [What the project contains](#what-the-project-contains)
- [Features](#features)
- [Tech stack](#tech-stack)
- [Architecture](#architecture)
- [Data and limits](#data-and-limits)
- [How to run](#how-to-run)
- [Documentation](#documentation)

## What it is

toy-raytracer traces rays through a fixed 3D scene of spheres, a ground plane and a triangle. It
models diffuse, metal and glass surfaces, averages many jittered samples per pixel, and writes the
result to a PNG or a PPM file. It uses only the Rust standard library.

![The fixed scene](docs/images/fixed-scene.png)

The fixed scene, rendered at 800 by 400 with 64 samples: a diffuse red sphere, a metal sphere, a
glass sphere, a ground plane and a triangle.

## What the project contains

- `src/` holds the renderer, one module per concept: `camera`, `ray`, `vec3`, `hittable`, `sphere`,
  `plane`, `triangle`, `material`, `rng` and `png`.
- `tests/cli.rs` runs the built binary and checks its images and exit statuses.
- `docs/` holds the specification and the documentation pages.
- `docs/brand/logo.svg`, `docs/diagrams/render-pipeline.svg` and `docs/images/fixed-scene.png` are
  the hand-written logo, the pipeline diagram and one render of the fixed scene.
- `Cargo.toml` declares no dependencies and no build script.

## Features

- Diffuse surfaces that scatter randomly around the surface normal.
- Metal surfaces that reflect with a fuzz factor and absorb reflections into the surface.
- Glass surfaces that refract by Snell's law, reflect on total internal reflection and blend the two
  with Schlick's approximation.
- Spheres with latitude and longitude texture coordinates.
- Infinite planes and triangles with barycentric coordinates.
- Face-side tracking and normals that always point against the incoming ray.
- Axis-aligned bounding boxes tested before the objects they hold.
- Jittered samples per pixel with gamma 2 correction on output.
- A seeded generator so the same options always produce the same bytes.
- A PNG writer built from stored deflate blocks, plus an ASCII PPM writer.
- A small command line with size, sample count, output path and format options, and a progress line
  on standard error.

## Tech stack

- Rust 2021 edition, standard library only.
- No crate dependency, no build script, no `unsafe`, no threads.
- Tests use the Rust test harness and the built binary.

## Architecture

The binary owns the command line and the scene. The render loop builds a camera ray for each jittered
sample, follows it through up to 50 bounces, and asks each hit's material to scatter it. A ray that
misses every object takes the sky colour. The resulting samples are averaged, gamma corrected, and
handed to exactly one writer.

![Render pipeline](docs/diagrams/render-pipeline.svg)

`main.rs` owns `Settings`, option parsing, the scene, the bounce loop and the progress line.
`hittable.rs` defines `HitRecord`, `Hittable`, `HittableList` and `Aabb`. `material.rs` defines the
material trait and the three materials. `png.rs` writes PNG chunks and checksums.

## Data and limits

- The default image is 400 by 200 pixels with 16 samples per pixel.
- Width and height must be at least 2; samples must be at least 1.
- Colour channels are `f64` in 0..=1 and become bytes after clamping and a square root.
- A ray that is still bouncing after 50 bounces is black.
- The scene is fixed in the source. It is not loaded from a file.
- The PNG writer stores scanlines without compression, so its files are larger than a compressed PNG.
- All randomness comes from one xorshift64* generator with the fixed seed `0x5EED_1234_5678_9ABC`.

## How to run

```sh
cargo run
```

This writes `render.png` at 400 by 200 with 16 samples. The full command line is:

```sh
cargo run -- --width 800 --height 400 --samples 32 --output scene.ppm --format ppm
```

The options are `--width`, `--height`, `--samples`, `--output <path>` and `--format png|ppm`. Without
`--format`, the output path's extension selects the format. A repeated option keeps its last value.

Render the documentation image the same way:

```sh
cargo run --release -- --width 800 --height 400 --samples 64 --output docs/images/fixed-scene.png
```

## Documentation

- [Requirements](/docs/requirements.md)
- [Rendering](/docs/rendering.md)
- [Materials](/docs/materials.md)
- [Geometry](/docs/geometry.md)
- [Command line](/docs/command-line.md)
- [Image output](/docs/image-output.md)
