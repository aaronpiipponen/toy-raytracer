![toy-raytracer logo](docs/brand/logo.svg)

# toy-raytracer

A small, dependency-free Rust raytracer that renders one fixed scene to a PNG or PPM file.

## Sections

- [Rendering](docs/rendering.md)
- [Materials](docs/materials.md)
- [Geometry](docs/geometry.md)
- [Command line](docs/command-line.md)
- [Image output](docs/image-output.md)
- [Requirements](docs/requirements.md)

## Features

- Diffuse, metal and glass materials, with up to 50 bounces per ray.
- Spheres, an infinite plane and a triangle in one fixed scene.
- A face side and texture coordinates recorded on every hit.
- Axis-aligned bounding boxes tested before the objects they hold.
- Jittered samples per pixel with gamma 2 correction and a fixed seed, so the
  same options always produce the same bytes.
- PNG output written by hand, with stored deflate blocks, plus ASCII PPM.
- A progress line on standard error while rendering.

![The fixed scene](docs/images/fixed-scene.png)

## Tech stack

Rust with no dependencies and no build script (`Cargo.toml` declares an empty
`[dependencies]` table). A single binary renders the scene; there are no
threads and no `unsafe`.

## Architecture

One concept per module in `src/`: `camera` builds rays, `ray` and `vec3` hold
the basic types, `rng` is the seeded generator, `hittable` defines hits,
bounding boxes and the scene list, `sphere`, `plane` and `triangle` are the
shapes, `material` scatters rays, `png` writes PNG files, and `main` owns the
scene, the render loop, the command line and the PPM writer.
Integration tests that run the built binary live in `tests/`.

## Data and limits

The scene is fixed in code; there is no scene file. The image must be at least
2 by 2 pixels, with at least 1 sample per pixel. PNG data is stored
uncompressed, so PNG files are larger than a compressed writer's would be.

## Run a copy

```sh
cargo run -- --output render.png
cargo run -- --width 800 --height 400 --samples 32 --output scene.ppm
cargo run -- --output scene.png --format png
cargo test
```

The defaults are 400 by 200 pixels, 16 samples, `render.png`, and the format
from the output file's extension. See [command-line](docs/command-line.md) for
the exit statuses.
