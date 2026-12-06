<p align="center">
  <img src="/docs/assets/brand/logo.svg" alt="toy-raytracer">
</p>

<h1 align="center">toy-raytracer</h1>

A dependency-free Rust raytracer that renders one fixed scene to a PNG or PPM image.

---

**Contents**

- [Why it exists](#why-it-exists)
- [What exists in the project](#what-exists-in-the-project)
- [Features](#features)
- [Tech stack](#tech-stack)
- [Architecture](#architecture)
- [Data and limits](#data-and-limits)
- [Run your own copy](#run-your-own-copy)
- [Documentation](#documentation)

## Why it exists

A raytracer shows how a camera, surfaces and light produce an image, one ray at a time. The source shows that path and depends on the Rust standard library and nothing else. The fixed scene and the fixed seed make each render reproducible, so two images of the same options can be compared.

## What exists in the project

- The renderer: camera rays, scene traversal, material scattering and a sky gradient.
- The materials: diffuse, metal and glass.
- The shapes: spheres, infinite planes and triangles, each with a hit test and texture coordinates.
- The image writers: PNG and PPM.
- The command line: width, height, sample count, output path and format, with validation.
- The tests: unit tests in each module and command-line tests in `tests/cli.rs`.

## Features

The [requirements page](/docs/requirements.md) states every behavior in full.

### Fixed scene and camera

The scene holds a red diffuse sphere, a grey diffuse ground sphere, a metal sphere, a glass sphere and a green triangle under a blue sky gradient. A pinhole camera at the origin looks down the negative z axis with a viewport height of 2 and the image's aspect ratio. The fixed scene makes every render comparable.

![An 800 by 400 render of the fixed scene with a red sphere, a grey ground sphere, a metal sphere, a glass sphere, a green triangle and a blue sky gradient.](/docs/assets/screenshots/render.png)

### Three materials

Each surface has one of three materials. The diffuse material scatters in random directions around the surface normal and attenuates by its albedo. The metal material reflects about the normal with a fuzz factor in 0 to 1. The glass material refracts by its refractive index, reflects on total internal reflection, and chooses reflection by Schlick's approximation otherwise.

### Spheres, planes and triangles

Spheres, infinite planes and triangles each answer a ray hit and report the distance, point, face side, normal and texture coordinates. A ray tests an object's axis-aligned bounding box before the object, and an infinite plane has no box.

### Seeded reproducibility

Every random choice comes from the xorshift64* generator in `src/rng.rs`, which starts from seed 7. The same options produce the same image bytes.

### PNG and PPM output

The PNG writer emits 8-bit RGB with one `IDAT` chunk of stored deflate blocks and correct CRC-32 and Adler-32 checksums, with no external crate. The PPM writer emits a text P3 image. The output extension selects the format, and `--format` overrides it.

### Command line

The binary takes `--width`, `--height`, `--samples`, `--output` and `--format`. The defaults are 400 by 200, 16 samples, `render.png` and the format from the output extension. Bad input prints an error and the usage line, then exits with status 2.

## Tech stack

The crate uses the Rust standard library and no third-party crates.

| Layer | Technology | Role |
|---|---|---|
| Language and build | Rust 2021 edition, crate version 0.1.0, `cargo` | Compiles the binary and runs its tests |
| Rendering | Rust standard library | Camera ray generation, scene traversal, the shading loop and the sky gradient |
| Geometry | Rust standard library | Vectors, rays, spheres, planes, triangles and bounding boxes |
| Randomness | xorshift64* in `src/rng.rs`, seeded with 7 | Jitters samples and chooses scatter directions |
| Image output | Rust standard library | PNG chunks with stored deflate blocks, and text PPM |
| Tests | `cargo test` with the built-in harness | Module unit tests and the command-line tests in `tests/cli.rs` |

## Architecture

`src/main.rs` owns the command line, the fixed scene, the render loop and the choice between PNG and PPM. Each other module owns one part of the ray path: the camera, the ray and vector types, the scene list and hit record, the bounding box, the three shapes, the three materials, the PNG writer and the random generator.

### Repository layout

All source is in the [`src/`](/src) folder.

- [`src/main.rs`](/src/main.rs) owns the command line, the fixed scene, the render loop and the output choice.
- [`src/camera.rs`](/src/camera.rs) generates a ray for a viewport point.
- [`src/vec3.rs`](/src/vec3.rs) holds the vector and colour type.
- [`src/ray.rs`](/src/ray.rs) holds a ray's origin, direction and a point along it.
- [`src/hittable.rs`](/src/hittable.rs) holds the hit record, the `Hittable` trait and the scene list.
- [`src/aabb.rs`](/src/aabb.rs) holds the axis-aligned bounding box and its ray test.
- [`src/sphere.rs`](/src/sphere.rs) implements the sphere hit test and its latitude and longitude texture coordinates.
- [`src/plane.rs`](/src/plane.rs) implements the infinite plane hit test and its texture coordinates.
- [`src/triangle.rs`](/src/triangle.rs) implements the Möller-Trumbore triangle hit test and its barycentric texture coordinates.
- [`src/material.rs`](/src/material.rs) holds the `Material` trait and the diffuse, metal and glass materials.
- [`src/png.rs`](/src/png.rs) writes the PNG file.
- [`src/rng.rs`](/src/rng.rs) holds the seeded random generator.

A camera ray passes through the scene list, scatters from a material and reaches the writer.

![The render pipeline from a camera ray through the scene list and a material scatter to the output writer.](/docs/diagrams/render-pipeline.svg)

## Data and limits

- The program reads no external data or files. The scene, camera, seed and defaults are constants in `src/main.rs`.
- One fixed scene holds five objects and a sky gradient.
- The random generator is seeded with 7, so the same options produce the same image bytes.
- Rendering runs on one thread.
- The crate has no dependencies.
- The PNG writer stores image data in uncompressed deflate blocks inside one `IDAT` chunk, so the file holds the raw scanlines.
- A pixel averages the configured number of jittered samples, with gamma 2 correction, and a ray path stops after 50 bounces.
- An infinite plane reports no bounding box and is tested for every ray.

## Run your own copy

### Prerequisites

- A Rust toolchain with `cargo` that supports the 2021 edition.

1. Build the release binary.

   ```bash
   cargo build --release
   ```

   The command writes `target/release/toy-raytracer`.

2. Render the default image.

   ```bash
   cargo run --release
   ```

   The command writes `render.png` at 400 by 200 pixels with 16 samples per pixel and prints the share of rows done on standard error.

3. Set the image size and sample count.

   ```bash
   cargo run --release -- --width 800 --height 400 --samples 32 --output scene.png
   ```

   The command writes an 800 by 400 PNG named `scene.png`.

4. Write a PPM image.

   ```bash
   cargo run --release -- --format ppm --output scene.ppm
   ```

   The command writes a text P3 PPM named `scene.ppm`.

5. Run the tests.

   ```bash
   cargo test
   ```

   The command runs the unit tests in each module and the command-line tests, and reports every test as `ok`.

### Options

| Option | Default | Validation |
|---|---|---|
| `--width` | 400 | Whole number of at least 2 |
| `--height` | 200 | Whole number of at least 2 |
| `--samples` | 16 | Whole number of at least 1 |
| `--output` | `render.png` | A file path to write |
| `--format` | The output extension, `png` or `ppm` | `png` or `ppm`, and an explicit value overrides the extension |

A command-line error prints an error and the usage line to standard error and exits with status 2. A render or write failure exits with status 1. No image file is written on a command-line error.

The [build and run page](/docs/building.md) gives the full procedure, option table and quality gates.

## Documentation

- [Requirements](/docs/requirements.md) states every behavior the program implements.
- [Rendering](/docs/rendering.md) explains the renderer, the materials, the shapes and the image writers.
- [Modules](/docs/modules.md) explains the source modules and what each one owns.
- [Building](/docs/building.md) gives the build, render, option, test and quality-gate procedure.
