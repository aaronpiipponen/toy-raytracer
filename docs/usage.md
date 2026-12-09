# Run a render

The program renders one fixed scene and writes the image to a PNG or PPM file.

## Render the default scene

Build and run the program with no options to write the default image:

```bash
cargo run --release
```

The render writes `render.png` in the current directory. The scene holds a red sphere, a gray ground, a metal sphere on the right, a glass sphere on the left, and a blue triangle. Every run of the same command produces the same image.

## Options

| Option | Value | Default |
| --- | --- | --- |
| `--width` | Image width in pixels, at least 2 | `400` |
| `--height` | Image height in pixels, at least 2 | `200` |
| `--samples` | Rays per pixel, at least 1 | `16` |
| `--output` | Path of the image file | `render.png` |
| `--format` | `png` or `ppm` | The output file extension |

Each option takes one value after it. A larger sample count averages more rays per pixel.

## Choose the format

An explicit `--format` sets the image format and takes precedence over the output file extension. Without `--format`, a `.png` extension writes a PNG image and a `.ppm` extension writes a PPM image. Any other extension with no explicit format is rejected before rendering starts.

## Progress and output

The render prints a progress line on standard error. The line shows the share of image rows finished, as a percentage, and updates as each row completes. The image file is written when the run finishes.

## Rejected input

An unknown option, a missing value, a value that is not a whole number or is below its minimum, or an unknown format prints the usage line and exits with a non-zero status. No image is written in any of these cases. A failure to write the output file prints an error and exits with a non-zero status.

## Examples

Write the default image at 400 by 200 pixels with 16 samples per pixel:

```bash
cargo run --release
```

Write a small image with fewer samples:

```bash
cargo run --release -- --width 160 --height 90 --samples 4
```

Write a PPM image:

```bash
cargo run --release -- --format ppm --output scene.ppm
```
