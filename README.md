<p align="center">
  <img src="/docs/assets/brand/logo.svg" alt="toy-raytracer" width="360">
</p>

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

## Why it exists

The program turns a fixed arrangement of surfaces and materials into a reproducible image, so the effect of each material is visible in one render.

The program follows three principles. It is one Rust program with no dependencies beyond the standard library. Every random choice comes from a seeded generator, so the same options write the same image. The scene is fixed and fits in one source function.

## What exists in the project

- `README.md` gives the entry point to the project and its commands.
- `docs/` holds the requirements and the command-line, rendering and architecture pages.
- `src/` holds the Rust modules for the renderer, geometry, materials and image writers.
- `tests/` holds the command-line integration tests.
- `Cargo.toml` declares the package name, version and edition and lists the dependencies.

## Features

The [rendering page](/docs/rendering.md) explains how one image is produced, the [command-line page](/docs/command-line.md) lists the options, and the [architecture page](/docs/architecture.md) describes the modules.

### Materials

Each surface carries a material that decides how an incoming ray leaves it. The diffuse material scatters in a random direction around the normal and attenuates by its albedo. The metal material reflects about the normal with a fuzz factor, and a reflection that points into the surface is absorbed.

The glass material refracts by its refractive index, reflects on total internal reflection, and otherwise reflects with Schlick's approximation. It attenuates by a factor of one.

### Scene geometry

Geometry turns a ray into the nearest surface point and the data a material needs. The fixed scene uses four spheres and one triangle, and the geometry modules define an infinite plane. Every hit records the face side, a normal that faces against the ray, texture coordinates and the material. The scene list returns the nearest hit, testing an object's box first when it has one.

### Sampling and reproducibility

Each pixel averages a configurable number of jittered rays, 16 by default, and the output applies gamma 2 correction. All randomness comes from a seeded generator, so the same options produce the same image bytes.

### Output and command line

The program writes an 8-bit RGB PNG through an in-tree writer, and it can write a P3 PPM instead. Width, height, samples, output path and format are set on the command line. The render prints row progress on standard error. The defaults are 400 by 200 pixels, 16 samples, `render.png` and a format taken from the output file's extension.

## Tech stack

| Layer | Technology | Role |
|---|---|---|
| Language | Rust, edition 2021 | Builds the renderer, command line and image writers. |
| Runtime library | Rust standard library | Provides file access, standard error and process exit. |
| PNG output | In-tree writer, `src/png.rs` | Encodes 8-bit RGB with one IDAT chunk of stored deflate blocks. |
| PPM output | In-tree writer, `src/main.rs` | Encodes a P3 text image. |
| Randomness | In-tree xorshift64* generator, `src/rng.rs` | Produces every random value from one seed. |

## Architecture

`src/main.rs` owns behavior. It resolves the command line into `Settings`, builds the scene, runs the render loop, prints progress and selects the output writer. The `Material` and `Hittable` traits in `src/material.rs` and `src/hittable.rs` define how surfaces scatter and how shapes report hits. Each material and shape implements its behavior in its own module, and rendering state is local to one run, with `Settings` holding the resolved options and the scene and generator built inside `render`. A command-line change belongs in `parse_args` and the constants at the top of `src/main.rs`, a material change in `src/material.rs`, and a shape change in that shape's module.

### Repository layout

The modules under `src/` are compiled by `src/main.rs`, and unit tests sit beside the code they cover.

- [`/src/`](/src/) holds the Rust modules for the renderer, geometry, materials and image writers.
- [`/docs/`](/docs/) holds the requirements and the command-line, rendering and architecture pages.
- [`/tests/`](/tests/) holds the command-line integration tests.

## Data and limits

Every render uses the scene built into the program, and the program reads no scene file or other external input. The generator is seeded with 7, so the same options produce the same image. Rays stop after 50 bounces, and a ray that reaches the limit contributes black. Output is a PNG or a P3 PPM.

| Limit | Value |
|---|---|
| Seed | 7 |
| Bounce limit | 50 bounces, then black |
| Minimum width | 2 pixels |
| Minimum height | 2 pixels |
| Minimum samples | 1 |

## Run your own copy

The build needs the following.

- A Rust toolchain with `cargo`.
- No external crates.

1. Run `cargo build`. The command writes the binary to `target/debug/toy-raytracer`.
2. Run `cargo test`. The command runs the unit tests and the command-line tests and reports each result.
3. Run `cargo run --release -- --output image.png`. The run prints row progress on standard error and writes `image.png`.

The [command-line page](/docs/command-line.md) lists every option, its default and its limit.
