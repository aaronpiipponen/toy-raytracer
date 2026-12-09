<p align="center">
  <img src="/docs/assets/brand/logo.svg" alt="toy-raytracer" width="420">
</p>

<p align="center">A dependency-free Rust raytracer that renders one fixed scene.</p>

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

A raytracer follows the paths of light rays from a camera into a scene. This project renders one scene with three materials, so a run shows how reflection, refraction and diffuse scattering combine into an image. A fixed seed makes every run reproducible, which makes the output easy to compare.

The renderer uses only the Rust standard library, draws all randomness from one seeded generator and runs on one thread.

## What exists in the project

- `src/` holds the renderer modules.
- `tests/` holds the command-line integration tests.
- `docs/` holds the requirements and the rendering, command-line and architecture pages.
- `docs/assets/` holds the brand logo and a rendered scene.
- `Cargo.toml` holds the package metadata, with no dependencies.

## Features

The program renders one fixed scene. The image below shows its three materials: a red-brown diffuse sphere, a glass sphere and a metal sphere, with a diffuse triangle above them.

![A rendered scene with a red-brown sphere in the center, a glass sphere at the left edge, a metal sphere at the right, a gray triangle above and a pale ground below a blue sky.](/docs/assets/scene.png)

### Diffuse, metal and glass materials

A material decides the attenuation and the direction of the scattered ray. Diffuse scatters around the normal, metal reflects with an optional blur, and glass refracts by its refractive index and reflects at grazing angles.

### Spheres, planes and triangles

The renderer intersects rays with spheres, infinite planes and triangles. Each hit records the face side, the normal against the ray and texture coordinates. An object with finite extent reports an axis-aligned bounding box, and the scene tests that box before the shape.

### Jittered sampling

Each pixel averages 16 jittered samples by default. The samples spread inside the pixel to soften edges, and the average gets gamma 2 correction on output. A higher `--samples` value reduces noise.

### Reproducible output

All randomness comes from one xorshift64* generator seeded with 7. The same scene and options produce the same pixels and the same file bytes.

### PNG and PPM output

The program writes PNG without an external crate: one image data chunk with stored deflate blocks and correct CRC-32 and Adler-32 checksums. It also writes a `P3` PPM. The command line picks the format.

### Command line and progress

Options set the width, height, sample count, output path and format. The defaults are 400 by 200, 16 samples and `render.png`. A progress line on standard error reports each finished row.

The [rendering page](/docs/rendering.md) states the exact scattering and sampling rules.

## Tech stack

| Layer | Technology | Role |
|---|---|---|
| Language | Rust, 2021 edition | Compiles to one binary with no external crates |
| Package | `toy-raytracer` 0.1.0 | Names the binary and its version |
| Rendering | Ray tracing in `src/` | Traces camera rays through the scene and shades each hit |
| Output | Hand-written PNG writer and PPM writer | Turns the pixel buffer into an image file |
| Randomness | xorshift64* in `src/rng.rs` | Supplies every jitter and material draw from one seed |
| Tests | `cargo test` | Runs unit tests and command-line integration tests |

## Architecture

`src/main.rs` owns the command line, the fixed scene, the render loop and the choice of writer. Each other module owns one concept: vectors, rays, the camera, bounding boxes, the scene list, materials, shapes, the PNG format or randomness. Rendering is single-threaded, and one seeded generator drives every random draw, so the image depends on the fixed scene and the options.

### Repository layout

- [`src/`](/src): the renderer modules, from vectors and rays to materials and the PNG writer.
- [`tests/`](/tests): the command-line tests that run the binary.
- [`docs/`](/docs): the requirements and the rendering, command-line and architecture pages.
- [`docs/assets/`](/docs/assets): the logo and a rendered scene image.

## Data and limits

The program reads its command-line arguments and the fixed scene in `src/main.rs`. It writes one image file and no other data. It uses no network, no configuration file and no external crate.

The scene is fixed in source, so a different scene needs a code change. A ray path stops after 50 scatters and returns black. The PNG writer stores uncompressed data, so its files are larger than compressed PNG files. Rendering runs on one thread.

## Run your own copy

Requirements:

- A Rust toolchain with Cargo and support for the 2021 edition.
- The repository checked out locally, with the working directory at its root.
- No external crates or services.

1. Build the release binary:

   ```bash
   cargo build --release
   ```

   The binary is written to `target/release/toy-raytracer`.

2. Render the default image:

   ```bash
   ./target/release/toy-raytracer
   ```

   The command writes `render.png` at 400 by 200, and the progress line ends at `200/200`.

3. Render a smaller image with fewer samples:

   ```bash
   ./target/release/toy-raytracer --width 80 --height 40 --samples 4 --output small.png
   ```

   The command writes `small.png` at 80 by 40.

4. Run the tests:

   ```bash
   cargo test
   ```

   Every unit test and command-line test passes.

The [command-line page](/docs/command-line.md) lists every option, and the [architecture page](/docs/architecture.md) maps the modules.
