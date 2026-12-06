# Command line

The program renders the fixed scene from a command line and writes the image to a PNG or PPM file.

## Requirements

A Rust toolchain with `cargo` builds and runs the program. The program uses only the Rust standard library, so the build downloads no external crates.

## Build and run

1. Run `cargo build`. The command compiles the program.
2. Run `cargo run --release -- --output image.png`. The run prints row progress on standard error and writes `image.png` in the working directory.

## Options

Each option takes its value as the next argument, and the options can appear in any order.

| Option | Default | Effect |
|---|---|---|
| `--width <pixels>` | 400 | Image width. At least 2. |
| `--height <pixels>` | 200 | Image height. At least 2. |
| `--samples <count>` | 16 | Rays per pixel. At least 1. |
| `--output <path>` | `render.png` | File that receives the image. |
| `--format png\|ppm` | The output extension | Output format. |

## Output format

The `--format` option selects PNG or PPM. An explicit `--format` wins over the output file extension. Without `--format`, the program reads the extension: `.png` selects PNG and `.ppm` selects PPM. An output path with any other extension and no `--format` is rejected before rendering.

## Progress

While rendering, the program prints one line on standard error with the completed rows, such as `120/200 rows`. The line updates as each row finishes and ends with a newline when the image is ready.

## Errors and exit status

| Status | Meaning |
|---|---|
| 0 | The image was written. |
| 1 | Rendering or writing the image failed. |
| 2 | An option or a value was rejected. |

A rejected option prints an error and the usage line on standard error, and the program writes no image.
