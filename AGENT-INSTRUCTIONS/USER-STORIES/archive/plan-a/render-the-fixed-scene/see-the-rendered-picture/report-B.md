# Report B: render-the-fixed-scene/see-the-rendered-picture

## Steps and results

- Step: 1. Render the scene with `/home/opc/.cargo/bin/cargo run --release`
  Result: pass
  Actual: Exit code `0`. Standard error held only Cargo's ordinary lines (`Finished \`release\` profile [optimized] target(s) in 0.01s` and `Running \`target/release/toy-raytracer\``), no panic text. Standard output began `P3` / `200 100` / `255`, and every following line shown was three whole numbers from 0 to 255. The first pixel line was `206 227 255`, so its blue (255) is greater than its red (206). The output was truncated by the tool after roughly the first 1,100 pixel lines, as the story predicted; the cut fell mid-number and the last visible token is a bare `2`, which is the truncation boundary, not a malformed pixel.

- Step: 2. Render it again with `/home/opc/.cargo/bin/cargo run --release`
  Result: pass
  Actual: Exit code `0` again. Same header (`P3` / `200 100` / `255`) and a first pixel of `206 227 255`. Every visible pixel line matched the first run line for line, through the same truncation point, and no error was reported.

- Step: 3. State the reference
  Result: pass
  Actual: Matched the pinned expectations: exit code `0`; header `P3`, `200 100`, `255`; three whole numbers 0–255 on every visible pixel line; first pixel blue (255) greater than red (206). No reference image or checksum compared, per the story. Pixel values seen are consistent with a sky-gradient top row: red drifts between 193 and 207 and green between 220 and 228, so values vary smoothly rather than being stuck on a single constant.

## Improvements
- The visible head of the output is dominated by sky gradient, so the interesting geometry (sphere, planes, materials) is never reachable through the tool's ~1,100-line truncation. A `--max-pixels` / region option, or a summary line on standard error (for example the canvas size and a fixed hash of the whole output), would let this story and other render checks verify more than the header without dumping the full PPM. Recording it here as a suggestion, not a defect.

## What works well
- The header and dimensions are exactly as specified on both runs, and the first pixel is a genuine sky blue (blue far above red), not a placeholder value.
- Determinism held: a second run reproduced the first run's visible pixel lines exactly, which is the core promise of the single seeded random sequence.
- Building and running produced no warnings, panic text or other noise on standard error beyond Cargo's own two lines.
- Every visible pixel line is well-formed, with three in-range components and one pixel per line, so the PPM body starts cleanly at the top-left.
