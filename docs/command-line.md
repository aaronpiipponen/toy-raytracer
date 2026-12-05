# Command line

How options become one `Settings` value, and what the program writes and returns.

The usage line is:

```text
usage: toy-raytracer [--width WIDTH] [--height HEIGHT] [--samples SAMPLES] [--output PATH] [--format png|ppm]
```

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `--width N` | 400 | Image width in pixels; at least 2. |
| `--height N` | 200 | Image height in pixels; at least 2. |
| `--samples N` | 16 | Jittered rays per pixel; at least 1. |
| `--output PATH` | `render.png` | Where the image is written. |
| `--format png\|ppm` | from the path | Image format; overrides the extension. |

Each option takes its value from the next argument. A repeated option keeps its last value. An
unknown option, a missing value, a value that does not parse, or a width, height or sample count
below its minimum prints the error and the usage line to standard error, writes no image, and exits
with status 2.

## Format selection

An explicit `--format` always wins. Without it, a `.png` extension selects PNG and a `.ppm` extension
selects PPM. Any other extension, or no extension, is an error with status 2.

## Output and exit statuses

- 0: the image was written.
- 1: the output file could not be written. The error goes to standard error.
- 2: the command line was rejected.

Standard output stays empty. The image goes only to the output file.

## Progress

While rendering, the program writes `Rendering: N/HEIGHT rows (P%)` to standard error, overwriting
one line with a carriage return. It ends the line when rendering finishes. The progress line never
changes the image bytes.

## Examples

```sh
cargo run
cargo run -- --width 800 --height 400 --samples 32 --output scene.png
cargo run -- --output scene.ppm
cargo run -- --output scene.dat --format png
```
