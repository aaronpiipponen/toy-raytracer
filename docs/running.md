# Running the raytracer

This page builds the program, runs the tests, and renders the fixed scene to a PNG or PPM file.

## Prerequisites

Install a Rust toolchain that provides `cargo`. The package declares no dependencies beyond the Rust standard library in `Cargo.toml`, so a build needs no crate downloads.

Open a terminal in the repository root for every command on this page.

## Build, test, and render

1. Run `cargo build` to compile a debug build. Cargo prints a finished message and places the executable under `target/debug/toy-raytracer`.
2. Run `cargo test` to run the test suite. Cargo prints one result line per test and a summary with zero failures on a passing run.
3. Run `cargo run --release -- --output image.png` to render with default settings at release speed. The program writes progress to standard error and leaves `image.png` in the repository root.
4. Run `cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/small.png` for a small fast render. The output file holds an 80 by 40 PNG.

## Command line options

Each option takes a separate value argument, for example `--width 400`. The equals form, such as `--width=400`, matches no option and causes an argument error. A repeated option takes the last value on the command line.

| Option | Default | Constraint | Effect |
| --- | --- | --- | --- |
| `--width` | 400 | Integer of 2 or more | Image width in pixels |
| `--height` | 200 | Integer of 2 or more | Image height in pixels |
| `--samples` | 16 | Integer of 1 or more | Rays per pixel, averaged into one color |
| `--output` | `render.png` | Any path that the file write accepts | Destination file path |
| `--format` | Format from the output extension | `png` or `ppm` | Output format, overriding the extension |

Values parse as unsigned integers, so negative values, fractions, and text cause an argument error. Width and height have a minimum of 2 because the sampling code divides by width minus 1 and by height minus 1.

## Choosing the output format

An explicit `--format png` or `--format ppm` sets the format for any output path, including a path with a different extension or with no extension.

Without `--format`, the code reads the output path extension. The extension `png` selects PNG and the extension `ppm` selects PPM. Any other extension, and a path with no extension, causes an argument error with the message `unrecognised extension for output <path>`. Matching is case sensitive, so `PNG` in place of `png` also causes that error.

## Progress and reproducibility

During rendering, the program writes one progress counter to standard error after each row. The counter has the form `<rows done>/<height> rows` and updates in place on one line. A newline ends the progress line after the final row.

Every render uses one random number generator seeded with the fixed value 7, defined as `SEED` in `src/main.rs` and consumed through `Rng` in `src/rng.rs`. The same width, height, sample count, and output format therefore produce the same file bytes on every run. The test `render_is_reproducible_for_the_same_options` in `src/main.rs` checks equality of two renders with the same options.

## Output files

A PNG output is an 8-bit RGB PNG. One filter byte precedes each scanline, the `png` module in `src/png.rs` writes the data as one `IDAT` chunk of stored deflate blocks, and each chunk carries a CRC-32. The Adler-32 checksum covers the uncompressed scanline data.

A PPM output is a plain text P3 file. The header lines give `P3`, the width and height, and the maximum value 255. Each following line holds one pixel as three decimal values for red, green, and blue.

## Errors and exit codes

| Exit code | Condition | Output |
| --- | --- | --- |
| 0 | Rendering and file writing succeed | Progress lines on standard error |
| 1 | Encoding or writing the output file fails | `error: <message>` on standard error |
| 2 | Argument parsing fails | `error: <message>` and a usage line on standard error |

Argument errors cover an unknown option, a missing option value, a non-integer value, a width or height below 2, a sample count below 1, a `--format` value other than `png` or `ppm`, and an output extension that the parser rejects without `--format`. The usage line reads `usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]`.

A write error follows a completed render when the destination path cannot be written, for example a folder that does not exist. Encoding errors in the in-memory step also exit with code 1, because the encode and write steps share the `run` function return path in `src/main.rs`.

## Related pages

The [requirements](/docs/requirements.md) page states the overall behavior. The [rendering](/docs/rendering.md) page describes sampling, ray color, and material outcomes during a render.
