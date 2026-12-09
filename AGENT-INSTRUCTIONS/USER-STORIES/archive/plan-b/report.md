# User test: plan-b

## Coverage
| Story | A | B |
|---|---|---|
| check-the-geometry/run-the-geometry-checks | pass | pass |
| render-the-fixed-scene/see-the-whole-image | fail | pass |

## Problems

### P1 Release render output is truncated, so the whole image cannot be inspected
- Story: render-the-fixed-scene/see-the-whole-image (A)
- Steps: Run `/home/opc/.cargo/bin/cargo run --release` and inspect stdout as a 200x100 PPM: check the header, the sky, the triangle, the centre sphere and the ground sphere, and count all 20,000 pixel lines.
- Expected: The complete image is visible: header `P3`, `200 100`, `255`, followed by 20,000 pixel lines carrying the sky, the triangle (`127 127 255`), the centre sphere and the ground sphere, all in range.
- Actual: The run exits `0` with a correct header and in-range first rows, but `tester_cli` truncates stdout after roughly the first 1,100 pixel lines (the `[output truncated]` note appears mid-stream), so only sky rows are seen. The triangle's run, the ground sphere and the total line count cannot be observed. The B run hit the same truncation and could not verify the triangle or sphere rows.
- Kind: non-interactive
- Status: candidate

### P2 The before/after comparison has no reference image
- Story: render-the-fixed-scene/see-the-whole-image (A)
- Steps: Compare the rendered image with how it looked before the bounding-box skip was added.
- Expected: The current render can be compared with a known earlier render (a reference image or equivalent stand-in).
- Actual: No reference image or checksum is supplied and no permitted command compares outputs, so the "looks the way it did before" check cannot be made.
- Kind: ui-interactive
- Status: candidate
