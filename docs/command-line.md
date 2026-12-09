# Command line

The program renders the fixed scene to one image file, with options for the image size, sample count, output path and format.

## Before you start

The program needs a Rust toolchain with Cargo and support for the 2021 edition. It has no external crates, no configuration file and no environment variables.

Build a release binary from the repository root:

```bash
cargo build --release
```

The binary is written to `target/release/toy-raytracer`. Run that file directly, or put `cargo run --release --` before the options to build and run in one command.

## Options

Every option takes the next argument as its value:

| Option | Value | Default | Effect |
|---|---|---|---|
| `--width` | Pixels, at least 2 | 400 | Image width |
| `--height` | Pixels, at least 2 | 200 | Image height |
| `--samples` | Count, at least 1 | 16 | Rays averaged per pixel |
| `--output` | Path | `render.png` | File to write |
| `--format` | `png` or `ppm` | The output extension | Image format |

The program reads the arguments two at a time, so an option at the end of the line has no value and is rejected. An unknown option, a value that is not a number, a value below its minimum, a missing value and an unknown format each print an error line and the usage line, then exit with status 2.

A file already at the output path is overwritten. The program writes nothing to standard output.

## Choose the format

An explicit `--format` wins over the output file's extension. Without it, the extension decides: `.png` selects PNG and `.ppm` selects PPM. Any other extension, or no extension, is an error.

The format controls the bytes, not the file name. A command with `--output image.ppm --format png` writes a PNG file named `image.ppm`.

## Run a render

1. Build the binary with `cargo build --release`. The command writes `target/release/toy-raytracer`.

2. Run it with no options:

   ```bash
   ./target/release/toy-raytracer
   ```

   The command renders a 400 by 200 image with 16 samples per pixel and writes `render.png`. The progress line on standard error ends at `200/200`.

3. Set the size and sample count:

   ```bash
   ./target/release/toy-raytracer --width 80 --height 40 --samples 4 --output small.png
   ```

   The command writes `small.png`, an 80 by 40 image with four samples per pixel. A lower sample count renders faster and shows more noise.

4. Select PPM with the output extension:

   ```bash
   ./target/release/toy-raytracer --width 80 --height 40 --samples 4 --output small.ppm
   ```

   The command writes `small.ppm` as a `P3` text file with 8-bit channels.

5. Reject a bad value:

   ```bash
   ./target/release/toy-raytracer --width 1
   ```

   The command prints an error line and the usage line, exits with status 2, and writes no image.

## Progress and exit status

While rendering, the program reports the share of finished rows on standard error. After each row it writes a carriage return, the number of finished rows, a slash and the height, so the line updates in place. A newline follows the last row.

| Status | Meaning |
|---|---|
| 0 | The image was written |
| 1 | The render or the file write failed, and an error line names the error |
| 2 | An argument was rejected, and the error line and usage line were printed |
