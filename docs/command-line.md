# Command line

The binary takes five options, each with its value in the next argument.

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `--width` | 400 | Image width in pixels, at least 2 |
| `--height` | 200 | Image height in pixels, at least 2 |
| `--samples` | 16 | Jittered rays per pixel, at least 1 |
| `--output` | `render.png` | Output file path |
| `--format` | from the output extension | `png` or `ppm` |

A repeated option keeps its last value.
`parse_settings` in `src/main.rs` resolves the arguments once into a `Settings`
value holding the width, height, sample count, output path and format.

## Format selection

An explicit `--format` wins over the output file's extension.
A `.png` extension selects PNG and a `.ppm` extension selects PPM;
the comparison ignores case.
Any other extension, with no explicit format, is an error.
`main` then renders once and calls exactly one writer: `write_png` in
`src/png.rs` or `write_ppm` in `src/main.rs`.
Standard output stays empty; the image goes only to the output file.

## Errors and exit statuses

An unknown option, a missing value, a value that does not parse, a width or
height below 2, a sample count below 1, an unknown format, or an unusable
output extension prints an error and a usage line to standard error and exits
with status 2, creating no output file.
An unwritable output path prints an error and exits with status 1.
Success exits with status 0.

## Progress line

While rendering, `render` writes the share of rows finished to standard error
as `Rendering: N%`, overwriting one line with a carriage return after each row.
It ends the line with a newline when rendering finishes.
The progress line writes nothing to standard output or the image file, and the
image bytes are identical for the same options with or without it.
