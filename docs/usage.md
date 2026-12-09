# Running the raytracer

This page shows how to build the raytracer, render the fixed scene, and choose the image size and format.

## Prerequisites

A Rust toolchain that provides `cargo`. The crate declares no dependencies beyond the Rust standard library, so the build needs nothing else.

## Build and test

1. Run `cargo build --release`. Cargo compiles the crate and writes the binary to `target/release/toy-raytracer`.
2. Run `cargo test`. The command runs the unit and integration tests, reports each test as passed, and exits with status 0 when every test passes.

## Render with defaults

Run `cargo run --release`. The command renders 400 by 200 pixels with 16 samples per pixel and writes `render.png` in the working directory.

Standard error carries the progress line, which ends as:

```text
rendering: 200/200 rows
```

## Render with options

Pass options after `--` so that `cargo` forwards them to the binary:

```bash
cargo run --release -- --width 800 --height 400 --samples 64 --output large.png
```

The command writes `large.png` at 800 by 400 pixels with 64 samples per pixel. The progress line counts 400 rows.

The [requirements](/docs/requirements.md) list the option set, and the [rendering model](/docs/rendering.md) explains how the options affect the image.

## Choose the output format

When `--format` is absent, the output path's extension selects the format. A path ending in `png` produces a PNG image, and a path ending in `ppm` produces a P3 PPM image.

```bash
cargo run --release -- --output scene.ppm
```

An explicit `--format` wins over the extension. This command writes PPM data into `scene.png`, because `--format ppm` overrides the `png` extension:

```bash
cargo run --release -- --format ppm --output scene.png
```

## Read the progress line

Rendering runs to completion before the program writes the file. For each finished row, the program rewrites one line on standard error with the count of completed rows. The final line ends with a newline.

## Options

The command line accepts these options:

| Option | Default | Valid value |
| --- | --- | --- |
| `--width` | 400 | A whole number of at least 2 |
| `--height` | 200 | A whole number of at least 2 |
| `--samples` | 16 | A whole number of at least 1 |
| `--output` | `render.png` | A file path |
| `--format` | The output extension | `png` or `ppm` |

Only the lowercase extensions `png` and `ppm` select a format, so `image.PNG` does not. A path with no usable extension works only when `--format` is also given.

## Failure outcomes

The program rejects bad input before rendering starts. Any of these cases fails:

- An unknown option
- An option without a value
- A value that is not a whole number
- A number below its minimum
- An unknown format
- An output path with no usable extension

In every case, the program prints an `error:` line and the usage line to standard error, exits with status 2, and writes no file.

```text
usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]
```
