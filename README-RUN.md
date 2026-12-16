<p align="center">
  <img src="docs/assets/brand/logo.svg" alt="toy-raytracer" width="160">
</p>

A small Rust raytracer that renders one fixed scene to a PNG or PPM image.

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

toy-raytracer renders one fixed scene with a path tracing loop written in Rust.
The program exercises the parts of a raytracer in one codebase.
Renderers share those parts across scenes.
Each render follows a fixed seed.
The same options produce the same bytes on every run.

## What exists in the project

- [`src/main.rs`](/src/main.rs) holds the fixed scene, the render loop, the command line, and the PPM writer.
- [`src/vec3.rs`](/src/vec3.rs) defines three-component vectors for points, directions, and colors, plus the `Colour` type.
- [`src/ray.rs`](/src/ray.rs) defines a ray by an origin and a direction.
- [`src/camera.rs`](/src/camera.rs) defines a pinhole camera at the origin that looks down the negative z axis.
- [`src/hittable.rs`](/src/hittable.rs) defines the `Hittable` trait, the hit record, and the scene list type.
- [`src/sphere.rs`](/src/sphere.rs) defines spheres and their intersection test.
- [`src/plane.rs`](/src/plane.rs) defines infinite planes and their intersection test.
- [`src/triangle.rs`](/src/triangle.rs) defines triangles and their intersection test.
- [`src/aabb.rs`](/src/aabb.rs) defines axis-aligned bounding boxes and the ray-box test.
- [`src/rng.rs`](/src/rng.rs) defines the seeded generator behind every random choice.
- [`src/material.rs`](/src/material.rs) defines the `Material` trait and the diffuse, metal, and glass materials.
- [`src/png.rs`](/src/png.rs) defines the PNG writer.
- [`docs/requirements.md`](/docs/requirements.md) states what the program does.
- [`docs/running.md`](/docs/running.md) describes how to build and run a copy.
- [`docs/rendering.md`](/docs/rendering.md) describes the render loop and the output formats.
- [`docs/geometry-and-materials.md`](/docs/geometry-and-materials.md) describes the geometry types and the materials.
- [`docs/diagrams/render-pipeline.svg`](/docs/diagrams/render-pipeline.svg) diagrams the render pipeline.
- [`Cargo.toml`](/Cargo.toml) declares the package and its empty dependency list.

## Features

The program requirements live in [`docs/requirements.md`](/docs/requirements.md).

### Fixed scene render

The function `scene()` in [`src/main.rs`](/src/main.rs) builds four spheres.
A diffuse sphere sits at the centre of the view.
A large diffuse sphere forms the ground surface.
A metal sphere carries the material `Metal` with a fuzz factor of 0.3.
A glass sphere carries the material `Dielectric` with a refractive index of 1.5.
A ray that misses every object returns a sky gradient from white to blue.

### PNG writer with no dependencies

The module [`src/png.rs`](/src/png.rs) writes each image as an 8-bit RGB PNG.
The writer emits one IDAT chunk with zlib data in stored deflate blocks.
Stored blocks carry the scanline bytes without compression.
The writer computes the CRC-32 checksum for each chunk and the Adler-32 checksum for the zlib data.
`Cargo.toml` lists no dependencies.

### PPM option

The command line accepts `--format ppm` and writes a plain text PPM image.
The header names the format `P3`, the width, the height, and the maximum value 255.
Each pixel becomes one line with three decimal values.

### Reproducible seeded sampling

One generator drives every random choice in a render.
The module [`src/rng.rs`](/src/rng.rs) implements xorshift64* and starts from a fixed seed of 7 in [`src/main.rs`](/src/main.rs).
Each pixel averages a configurable number of samples with jitter inside the pixel.
A test in [`src/main.rs`](/src/main.rs) renders the same options twice and compares the pixel vectors.

### Command line sizing, samples, and format

The command line takes `--width`, `--height`, `--samples`, `--output`, and `--format`.
The defaults are a width of 400 pixels, a height of 200 pixels, 16 samples, the output path `render.png`, and the format from the output extension.
Width and height accept values of 2 or more.
Samples accept values of 1 or more.
An unknown option, a missing value, or a bad value prints an error line and a usage line to standard error and exits with status 2.
During a render, a progress line on standard error shows the share of rows done.

### Geometry types in the code

The module [`src/plane.rs`](/src/plane.rs) defines an infinite plane from a point and a normal and reports no bounding box.
The module [`src/triangle.rs`](/src/triangle.rs) defines a triangle from three vertices and a componentwise bounding box.
The module [`src/aabb.rs`](/src/aabb.rs) defines the bounding box type behind the scene list test.
The scene in [`src/main.rs`](/src/main.rs) contains spheres.
Tests in [`src/plane.rs`](/src/plane.rs), [`src/triangle.rs`](/src/triangle.rs), and [`src/aabb.rs`](/src/aabb.rs) cover each type.

## Tech stack

| Layer | Technology | Role |
|---|---|---|
| Language | Rust, edition 2021, standard library only | Every module and the render loop |
| Package | `toy-raytracer` version 0.1.0 in [`Cargo.toml`](/Cargo.toml) | Build declaration with an empty dependency list |
| Build tool | Cargo | Compiles the package and runs the tests |
| Image output | Hand-written PNG writer in [`src/png.rs`](/src/png.rs) | Writes PNG files with stored deflate blocks |
| Tests | Rust test harness in the source modules | Cargo runs the tests with `cargo test` |

## Architecture

The crate is one binary package.
The module [`src/main.rs`](/src/main.rs) owns the scene, the render loop, the command line, and the program entry point.
Each other module owns one concept and exposes it to `main.rs`.
The trait `Hittable` in [`src/hittable.rs`](/src/hittable.rs) defines the hit test and the bounding box that every geometry type provides.
The trait `Material` in [`src/material.rs`](/src/material.rs) defines scattering for the diffuse, metal, and glass materials.
The diagram shows the render pipeline from the command line to the output file.

![The render pipeline runs from the command line and the fixed scene through the camera, the hit tests, and material scattering to the pixel colors, and then to the PNG or PPM writer and the output file.](/docs/diagrams/render-pipeline.svg)

### Repository layout

- [`src/`](/src) holds every Rust source module.
- [`docs/`](/docs) holds the requirements page, the running page, the rendering page, the geometry and materials page, the diagrams folder, and the brand assets.

## Data and limits

- The program reads no external data file.
- The scene is fixed in code in the function `scene()` in [`src/main.rs`](/src/main.rs).
- Rendering runs in one thread in the loop in the function `render()` in [`src/main.rs`](/src/main.rs).
- A ray scatters up to a bounce limit of 50.
- A ray that reaches the bounce limit returns black.
- Output colors pass through gamma 2 correction in the function `to_byte()` in [`src/main.rs`](/src/main.rs).
- The PNG writer stores scanlines in uncompressed deflate blocks inside one IDAT chunk.
- Width and height accept values of 2 or more (a value of 0 or 1 prints a usage line).
- Samples accept values of 1 or more (a value of 0 prints a usage line).
- The format comes from `--format` when the option appears and otherwise from the output extension.
- An output extension other than `png` or `ppm` prints an error line and a usage line and exits with status 2.

## Run your own copy

The page [`docs/running.md`](/docs/running.md) gives the full run procedure.

Requirements:

- A Rust toolchain that supports edition 2021
- Cargo, included with the Rust toolchain

1. Run `cargo test` in the repository root.
   The test output reports each test result.
2. Run `cargo run --release -- --output image.png`.
   A progress line on standard error counts the finished rows.
   The file `image.png` appears in the repository root at 400 pixels by 200 pixels.
3. Run `cargo run --release -- --width 8 --height 4 --samples 4 --output small.png`.
   The file `small.png` appears with the requested size.
4. Run `cargo run --release -- --format ppm --output image.ppm`.
   The file `image.ppm` appears as plain text with one pixel per line.
