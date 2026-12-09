<p align="center">
  <img src="/docs/assets/brand/logo.svg" alt="toy-raytracer" width="440">
</p>

A dependency-free Rust raytracer that renders one fixed scene to a PNG or PPM image.

<p align="center">
  <a href="/Cargo.toml"><img src="https://img.shields.io/badge/version-0.1.0-a98ae0" alt="Version 0.1.0"></a>
</p>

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

A raytracer computes what a camera sees by tracing rays through each pixel and following the color along every ray's path. This project keeps that answer reproducible and self-contained. It uses only the Rust standard library, renders one fixed scene, and runs the render loop on one thread, so the same options produce the same bytes.

## What exists in the project

- [`/src/`](/src/) holds the crate modules, from vectors and shapes to materials, the camera, the random generator and the PNG encoder.
- [`/docs/`](/docs/) holds the requirements, usage, rendering and architecture pages.
- [`/tests/`](/tests/) holds the integration tests that drive the built binary.
- [`/Cargo.toml`](/Cargo.toml) holds the package manifest and the dependency list.
- [`/Cargo.lock`](/Cargo.lock) holds the locked version of the single package.

## Features

### One fixed scene

The scene holds a red diffuse sphere, a gray ground sphere, a metal sphere on the right, a glass sphere on the left and a blue triangle, under a sky gradient that runs from white at the bottom to blue at the top. The camera looks at the same point on every run. A fixed scene keeps every render comparable, so a change to the renderer shows against the same image. The [render pipeline](/docs/rendering.md) page follows one camera ray from the camera to the written pixel.

<p align="center">
  <img src="/docs/assets/screenshots/scene.png" alt="The rendered scene shows a red diffuse sphere in the center, a gray ground, a metal sphere on the right, a glass sphere on the left, a blue triangle and a blue sky gradient." width="640">
</p>

### Materials

Every surface has a material that decides how a hit ray scatters or whether it is absorbed. The three materials cover the main ways a surface redirects light. Diffuse scatters in a random direction around the surface normal and attenuates by its albedo. Metal reflects about the normal with a fuzz factor from 0 to 1, and a reflection that points into the surface is absorbed. Glass refracts by Snell's law with a refraction index of 1.5, reflects under total internal reflection, and otherwise chooses between reflection and refraction with Schlick's approximation.

### Shapes and bounding boxes

Spheres, infinite planes and triangles are the shapes a ray can hit. The three shapes cover curved, flat and triangular surfaces, and the box test keeps a ray from testing a distant shape in full. Each finite shape reports an axis-aligned bounding box, and the scene tests the box before the shape, which skips shapes the ray misses. An infinite plane has no finite box, so the scene tests it on every ray.

### Image output

The program writes 8-bit RGB PNG images with its own encoder, including the chunk checksums, and ASCII P3 PPM images. The in-repo writers keep the program free of image crates. Both formats carry the same gamma-corrected pixels.

### Command line

Five options set the image size, sample count, output path and format. The options set the render cost and the output without a code change. The defaults are 400 by 200 pixels, 16 samples and `render.png`. An explicit `--format` wins over the output file extension. A progress line on standard error reports the share of rows finished. A parse error prints the usage line and exits with status 2, and a write error exits with status 1. The [usage page](/docs/usage.md) lists every option and gives more examples.

## Tech stack

| Layer | Technology | Version | Role |
| --- | --- | --- | --- |
| Language | Rust | 2021 edition | Vectors, shapes, materials, the render loop and the command line |
| Build and test | Cargo | Bundled with the toolchain | Builds the binary, runs the tests and passes arguments to a run |
| Libraries | Rust standard library | Bundled with the toolchain | File and standard error output, math and process handling |
| Image output | The program's PNG and PPM writers | In-repo, 8-bit RGB and ASCII P3 | Encodes images without an external crate |

## Architecture

`src/main.rs` owns the fixed scene, the render loop, the command line and the write step. The scene is a `HittableList` of shapes. Each shape owns its intersection test and bounding box, and each material owns its scatter rule. The camera and the seeded generator are separate modules, and the PNG encoder lives in `src/png.rs`.

### Repository layout

- [`/src/`](/src/) holds the crate modules.
- [`/docs/`](/docs/) holds the documentation pages.
- [`/tests/`](/tests/) holds the integration tests.
- [`/Cargo.toml`](/Cargo.toml) holds the package manifest.

## Data and limits

No external data files and no crates outside the Rust standard library feed a render. The scene, the seed and the camera are fixed, so the same options give the same bytes. Rendering runs on one thread, and the source contains no `unsafe` code. A ray scatters at most 50 times, then returns black. Image width and height must be at least 2, and the sample count at least 1. The output formats are PNG and PPM.

> [!NOTE]
> The PNG writer stores uncompressed deflate blocks, so a PNG file is larger than a compressed PNG of the same image.

## Run your own copy

Prerequisites:

- A Rust toolchain with Cargo that supports the 2021 edition.

1. Build the release binary:

   ```bash
   cargo build --release
   ```

   Cargo reports `Finished` and writes the binary to `target/release/toy-raytracer`.

2. Render the default image:

   ```bash
   cargo run --release
   ```

   A progress line on standard error reports the share of rows finished, and `render.png` appears in the current directory at 400 by 200 pixels with 16 samples.

3. Run the test suite:

   ```bash
   cargo test
   ```

   The unit tests and the integration tests report passing.

4. Check the formatting and the lints:

   ```bash
   cargo fmt --check
   cargo clippy -- -D warnings
   ```

   Both commands exit with status 0 and print no warnings. `cargo fmt --check` prints nothing when the formatting matches.

The [run a render](/docs/usage.md) page covers every option and the full procedure.
