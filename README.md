<p align="center">
  <img src="/docs/assets/brand/logo.svg" alt="toy-raytracer" width="640">
</p>

A small, dependency-free Rust raytracer that renders one fixed scene to a PNG or PPM image.

---

**Contents**

- [Why it exists](#why-it-exists)
- [What exists in the project](#what-exists-in-the-project)
- [Features](#features)
- [Tech stack](#tech-stack)
- [Architecture](#architecture)
- [Data and limits](#data-and-limits)
- [Run your own copy](#run-your-own-copy)

## Why it exists

A raytracer computes the color each pixel receives from a camera, a set of surfaces and their materials. The renderer follows each ray from the camera through the scene, scatters it at surfaces, and accumulates the color it meets. A scene described in code becomes an image through one executable. The crate covers geometry, materials, sampling and output, and it builds with only the Rust standard library.

## What exists in the project

| Part | Contents |
| --- | --- |
| [`src/main.rs`](/src/main.rs) | Command line, render loop, fixed scene and output selection |
| [`src/camera.rs`](/src/camera.rs) | Pinhole viewport and ray generation |
| [`src/ray.rs`](/src/ray.rs) | A ray's origin, direction and the point along the ray |
| [`src/hittable.rs`](/src/hittable.rs) | `HitRecord`, the `Hittable` trait and the scene list |
| [`src/aabb.rs`](/src/aabb.rs) | Ray test against an axis-aligned bounding box |
| [`src/material.rs`](/src/material.rs) | Diffuse, metal and glass scatter models |
| [`src/sphere.rs`](/src/sphere.rs) | Sphere intersection, texture coordinates and bounds |
| [`src/plane.rs`](/src/plane.rs) | Infinite plane intersection and texture coordinates |
| [`src/triangle.rs`](/src/triangle.rs) | Triangle intersection and bounds |
| [`src/vec3.rs`](/src/vec3.rs) | Vector arithmetic and the color type |
| [`src/rng.rs`](/src/rng.rs) | Seeded xorshift64* generator |
| [`src/png.rs`](/src/png.rs) | PNG chunk writer and checksums |
| [`tests/cli.rs`](/tests/cli.rs) | Integration tests that run the binary and decode its output |
| [`docs/`](/docs) | Requirements, usage, rendering model and architecture pages |
| [`Cargo.toml`](/Cargo.toml) | Crate metadata and the empty dependency list |

## Features

![The rendered scene: a large diffuse center sphere, a glass sphere on the left, a metal sphere on the right, a green triangle behind them, and a sky that fades from white at the horizon to blue above.](/docs/assets/render-scene.png)

Every feature below is part of one render pipeline, and the [rendering model](/docs/rendering.md) describes how a frame is produced.

### Materials

Materials decide what a ray does at a surface, which lets one hit interface produce matte, reflective and transparent objects. The fixed scene gives a diffuse material to the center sphere and the ground sphere, a metal material to the right sphere and a glass material to the left sphere. Diffuse scatters around the surface normal, metal reflects about the normal with a fuzz offset, and glass refracts by Snell's law and reflects at total internal reflection or by Schlick's approximation.

### Shapes and bounds

Sphere, triangle and infinite plane each implement the same hit interface, so the scene list treats them alike. Spheres and triangles report an axis-aligned bounding box, and the list tests the box before the shape and skips a shape whose box the ray misses. The fixed scene holds four spheres and one green triangle. An infinite plane has no box and is always tested.

### Sampling and reproducibility

Averaging several samples reduces the variance of a pixel's color, so each pixel takes a configurable count of jittered rays, 16 by default, and gamma 2 correction maps the average to display values. One xorshift64* generator seeded with 7 supplies every random draw, so the same options produce the same pixels.

### PNG and PPM output

The renderer writes PNG with its own writer, so a build needs only the standard library. The writer stores 8-bit RGB scanlines in uncompressed deflate blocks, with a CRC-32 on every chunk and an Adler-32 on the stream. A `.ppm` output path or `--format ppm` writes a P3 PPM image instead.

### Command line and progress

Options select the image size, sample count, output path and format, so one binary produces an image at any width and height of at least 2. Defaults render 400 by 200 pixels with 16 samples to `render.png`. A bad option or value fails before rendering with a usage line and exit status 2, and a progress line on standard error reports completed rows.

## Tech stack

| Layer | Technology | Role |
| --- | --- | --- |
| Language | Rust 2021 edition, crate version 0.1.0 | Implements the renderer and command line |
| Dependencies | Rust standard library only, no crate dependencies | Supplies file I/O, mathematics and process control |
| Build and test | Cargo from the installed toolchain | Compiles the crate and runs the tests |
| PNG output | PNG writer in `src/png.rs` | Emits 8-bit RGB PNG with stored deflate blocks |
| Randomness | xorshift64* generator in `src/rng.rs` | Supplies seeded sampling and scattering |
| Tests | `cargo test` | Runs unit tests beside the modules and the integration tests |

## Architecture

`src/main.rs` owns the command line, the render loop, the fixed scene and the output choice. The other modules own one part of the model: geometry, materials, randomness and file output. State lives in local values: the parsed settings, one generator and the pixel buffer. A behavior change belongs in the module that produces it. Unit tests beside the geometry and material modules cover their behavior, and integration tests cover the command line and output.

### Repository layout

- [`src`](/src) holds the crate modules listed above.
- [`tests`](/tests) holds the integration tests that run the built binary.
- [`docs`](/docs) holds the requirements, usage, rendering model and architecture pages, with the pipeline diagram and images.
- [`Cargo.toml`](/Cargo.toml) declares the crate and its empty dependency list.
- [`.gitignore`](/.gitignore) excludes the build directory and generated images outside the documentation assets.

## Data and limits

| Fact | Value |
| --- | --- |
| Scene source | Fixed in `src/main.rs`, with no scene file or external data |
| External input | None, with no model or network input |
| Bounce limit | 50 bounces, and a sample that reaches the limit is black |
| Random seed | 7, from one xorshift64* generator |
| Execution | Single-threaded rendering |
| PNG size | Stored deflate blocks, so PNG files are larger than compressed output |
| Width and height | Whole numbers of at least 2, defaulting to 400 by 200 |
| Samples | A whole number of at least 1, defaulting to 16 |
| Output | `render.png` by default, with the format from the extension or `--format png\|ppm` |

The [usage page](/docs/usage.md) lists the command-line minimums, defaults and failure outcomes.

## Run your own copy

Requirements:

- A Rust toolchain that provides `cargo`. Nothing else is needed.

1. Build the release binary.

   ```bash
   cargo build --release
   ```

   Cargo writes the binary to `target/release/toy-raytracer`.

2. Render the fixed scene with defaults.

   ```bash
   cargo run --release -- --output render.png
   ```

   The command writes a 400 by 200 PNG with 16 samples per pixel. The progress line ends with `rendering: 200/200 rows`.

3. Render a larger image.

   ```bash
   cargo run --release -- --width 800 --height 400 --samples 64 --output large.png
   ```

   The command writes an 800 by 400 PNG with 64 samples per pixel, and the progress line counts 400 rows.

4. Render a PPM image.

   ```bash
   cargo run --release -- --output scene.ppm
   ```

   The command writes a P3 PPM file named `scene.ppm`.

5. Run the tests.

   ```bash
   cargo test
   ```

   Cargo reports each unit and integration test as passed and exits with status 0.

The [usage page](/docs/usage.md) gives the full procedure, and the [requirements](/docs/requirements.md) list the behavior the program provides.
