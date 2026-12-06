# Build and run

This page builds the toy raytracer from source, renders the fixed scene and runs the test suite.

## Prerequisites

- A Rust toolchain with `cargo` that supports the 2021 edition.
- The `clippy` and `rustfmt` components for the quality gates.

## Build and render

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

## Options

| Option | Default | Validation |
|---|---|---|
| `--width` | 400 | Whole number of at least 2 |
| `--height` | 200 | Whole number of at least 2 |
| `--samples` | 16 | Whole number of at least 1 |
| `--output` | `render.png` | A file path to write |
| `--format` | The output extension, `png` or `ppm` | `png` or `ppm`, and an explicit value overrides the extension |

With no `--format`, the output extension selects the writer. A `.png` path writes PNG and a `.ppm` path writes PPM. Any other extension is rejected.

## Validation

A command-line error prints `error: <message>` and the usage line to standard error, exits with status 2, and writes no image. A failure while rendering or writing the output file prints `error: <message>`, exits with status 1, and stops.

An unknown option, an option without a value, a value that is not a whole number, a count below its minimum, an unknown format, or an output path with an extension other than `png` or `ppm` is a command-line error. The messages name the option or value that failed.

```bash
cargo run --release -- --samples 0
```

```text
error: --samples must be at least 1
usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]
```

```bash
cargo run --release -- --width wide
```

```text
error: --width expects a whole number, got wide
usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]
```

```bash
cargo run --release -- --nonsense
```

```text
error: unknown argument --nonsense
usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]
```

## Formats

PNG is the default for the `render.png` output and for any `.png` path. The PNG writer emits 8-bit RGB, one `IDAT` chunk of stored deflate blocks, a filter byte of 0 on each scanline, and CRC-32 and Adler-32 checksums. PPM uses the P3 text format with 8-bit channels. Both writers apply gamma 2 correction to each channel.

An explicit `--format` value chooses the writer even when the output extension names the other format.

```bash
cargo run --release -- --format ppm --output scene.png
```

The command writes a text P3 PPM named `scene.png`.

## Tests

```bash
cargo test
```

The command runs the unit tests in each module and the command-line tests in `tests/cli.rs`. The command-line tests check that PNG and PPM renders agree on pixel values, that rejected input exits non-zero without writing an image, and that the output extension and an explicit format select the writer. A passing run reports each test as `ok` and ends with `test result: ok`.

## Quality gates

1. Compile the crate.

   ```bash
   cargo build
   ```

   The command exits with status 0 and reports the finished build.

2. Run the test suite.

   ```bash
   cargo test
   ```

   The command exits with status 0 and reports every test as `ok`.

3. Lint the crate with warnings treated as errors.

   ```bash
   cargo clippy -- -D warnings
   ```

   The command exits with status 0 and reports no warnings.

4. Check the formatting.

   ```bash
   cargo fmt --check
   ```

   The command exits with status 0 and prints no diff.
