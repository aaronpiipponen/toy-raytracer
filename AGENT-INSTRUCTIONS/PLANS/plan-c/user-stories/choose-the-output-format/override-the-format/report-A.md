# Report A: choose-the-output-format/override-the-format

## Steps and results
- Step: Plain `.ppm` extension with no explicit format — `cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/tiny.ppm`
  Result: pass
  Actual: exit 0; render completed (25/50/75/100% progress) and the output was written without error.
- Step: Explicit PNG over a `.ppm` extension — `cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/forced.ppm --format png`
  Result: pass
  Actual: exit 0; the explicit `--format png` was accepted even though the extension is `.ppm`; no mismatch error.
- Step: Explicit PPM over a `.png` extension — `cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/forced.png --format ppm`
  Result: pass
  Actual: exit 0; the explicit `--format ppm` was accepted even though the extension is `.png`; no mismatch error.
- Step: Plain `.png` extension with no explicit format — `cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/from-extension.png`
  Result: pass
  Actual: exit 0; format derived from the `.png` extension with no error.
- Step: Explicit format value is validated regardless of extension — `cargo run --release -- --format gif --output /tmp/opencode/reject-format.png`
  Result: pass
  Actual: exit 2; `error: unknown format: gif` plus the usage line (`--format png|ppm`). The rejection names the explicit value, and the `.png` extension does not rescue it, which supports the explicit flag taking precedence.
- Step: Unsupported extension with no explicit format — `cargo run --release -- --output /tmp/opencode/reject-picture.jpg`
  Result: pass
  Actual: exit 2; `error: cannot derive a format from /tmp/opencode/reject-picture.jpg; pass --format png|ppm`. The extension alone drives format when no explicit one is given.
- Step: Default invocation with no arguments — `cargo run --release`
  Result: pass
  Actual: exit 0; default render completed without the need for `--format`.

### Evidence limitation
The configured CLI commands do not include any way to inspect the produced files (no `file`, `xxd`, `ls`, etc.), and the renderer prints nothing about the format it wrote. The actual bytes of `forced.ppm` (expected PNG) and `forced.png` (expected PPM) could therefore not be read back. Format correctness is inferred from exit status (exit 0 implies a successful write, as confirmed by the failing `/no-such-toy-raytracer-folder` case) and from the program's format validation messages above, which show `--format` is parsed and takes priority while the extension is used as the fallback. A direct magic-byte check would be needed to call this fully confirmed.

## Improvements
- Print the chosen output format (for example `wrote PNG to /tmp/opencode/forced.ppm`) after a successful render. Without it a user has no way from the CLI to tell whether `--format` actually overrode the extension, which is the very behaviour this story checks.

## What works well
- `--format png` and `--format ppm` override the file extension in both directions without an error.
- A plain `.png`/`.ppm` extension still selects the format when no explicit flag is passed.
- An underivable extension is rejected with a clear message pointing the user to `--format png|ppm`.
- An unknown `--format` value is rejected with a clear error and the usage line.
