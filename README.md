<p align="center"><img src="docs/assets/brand/logo.svg" alt="toy-raytracer" width="640"></p>

A dependency-free Rust raytracer that renders one fixed scene to a PNG or PPM file.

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

The project shows a complete path tracer in a small Rust program. A reader can follow one ray from the camera through geometry and material scattering to the bytes in an image file. The code uses the Rust standard library alone, so the whole rendering path is visible in the repository.

## What exists in the project

- `src/main.rs` holds the scene, the render loop, the command line, and the entry point.
- `src/vec3.rs`, `src/ray.rs`, and `src/camera.rs` hold vectors, rays, and the pinhole camera.
- `src/hittable.rs`, `src/aabb.rs`, `src/sphere.rs`, `src/plane.rs`, and `src/triangle.rs` hold hit records, bounding boxes, and shape intersection.
- `src/material.rs` holds diffuse, metal, and glass scattering.
- `src/png.rs` and `src/rng.rs` hold PNG writing and seeded randomness.
- `tests/cli.rs` holds command line integration tests over the built binary.
- [Requirements](/docs/requirements.md) states the program behavior in numbered form.

## Features

The [Rendering](/docs/rendering.md) page describes the image, the materials, the output formats, and the command line in full.

### Fixed scene render

The program renders one fixed scene of five objects with a pinhole camera at the origin. Each pixel averages a configurable number of jittered sample rays, with 16 samples per pixel by default. The scene holds a red diffuse sphere, a grey diffuse ground sphere, a metal sphere, a green diffuse triangle, and a glass sphere.

<p align="center"><img src="docs/assets/render-example.png" alt="The fixed scene render shows a red sphere in the center, a glass sphere on the left, and a small metal sphere on the right, over a grey ground under a blue sky gradient." width="640"></p>

### Diffuse metal and glass materials

Every object carries a material that scatters a ray and attenuates the color along the path. The diffuse material scatters around the normal and attenuates by albedo. The metal material reflects with a fuzz factor. The glass material refracts and reflects by refractive index. A path ends at the sky, at absorption, or at a bounce limit of 50 with a black color.

### Spheres triangles and planes

Spheres intersect by a quadratic equation, triangles by barycentric coordinates, and planes by a point and a normal. Every hit records a normal against the ray, a front face flag, and texture coordinates. The scene list tests a bounding box before an object, and a plane reports no bounding box. The fixed scene contains spheres and a triangle. The plane module sits outside the fixed scene and reaches the binary as dead code, with tests covering the type.

### PNG and PPM output

The program writes PNG with one IDAT chunk of stored deflate blocks and correct CRC-32 and Adler-32 checksums. The program writes PPM as P3 text. Both formats share gamma correction by square root before byte conversion. Stored deflate blocks make a PNG file larger than a PNG file from a compressing writer at the same dimensions.

### Command line control

Options set the width, the height, the samples per pixel, the output path, and the format. The format comes from the output extension, and an explicit format wins over the extension. Defaults are 400 by 200 pixels, 16 samples, and the output path `render.png`. Invalid input exits with code 2 and a usage line. A write error exits with code 1.

## Tech stack

| Layer | Technology | Role |
| --- | --- | --- |
| Language | Rust, 2021 edition | The program, with the standard library as the sole dependency source |
| Rendering | Handwritten raytracer modules in `src/` | Camera rays, geometry, materials, PNG and PPM writers, and seeded randomness |
| Tests | Built-in Rust test harness | Inline unit tests per module and binary level tests in `tests/cli.rs` |

## Architecture

The main module owns the scene, the render loop, output dispatch, and command line parsing. Geometry modules answer hit tests through one trait. Material modules answer scatter rules through one trait. The PNG writer and the PPM writer in the main module convert pixels to bytes, and the file write happens once per run.

### Repository layout

- [src/](/src/) holds the raytracer modules and the program entry point.
- [tests/](/tests/) holds the command line integration tests.
- [docs/](/docs/) holds the requirements, the rendering page, the code structure page, and the render pipeline diagram.

The render pipeline diagram shows the path from a camera ray to the output file.
![A camera ray passes through the scene list test and the hit record to material scatter, then to a scattered ray or the sky color, attenuation, sample averaging with gamma correction, PNG or PPM bytes, and the output file.](docs/diagrams/render-pipeline.svg)

## Data and limits

The scene is fixed in code. Dimensions, samples, output path, and format are the configurable values. Rendering runs on one thread in one pass over the pixels. All randomness comes from a generator seeded with 7, so the same options give the same bytes. A bounce limit of 50 caps each ray path and gives black beyond the limit. A plane extends without bound and reports no bounding box.

## Run your own copy

Requirements:

- A Rust toolchain with cargo.

1. Build and run the program.

```bash
cargo run --release
```

The command renders the default scene and writes `render.png` in the working directory. A progress line on standard error counts finished rows.

2. Run the test suite.

```bash
cargo test
```

The command runs the inline unit tests and the command line integration tests and reports a pass result for each test.
