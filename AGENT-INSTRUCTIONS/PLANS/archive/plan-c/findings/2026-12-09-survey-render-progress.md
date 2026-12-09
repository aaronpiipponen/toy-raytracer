# Survey - render loop and progress line (2026-12-09)

Read-only `ops-scout` area return for plan-c's closing survey.

## Verdict

Correct against `docs/requirements.md` item 13 and the plan's binding rules. No defect.

## Evidence

- `src/main.rs:72` - `for row in (0..height).rev()`; top row rendered first.
- `src/main.rs:81` - `pixels.push(colour / samples as f64)`; average is `sum / samples`.
- `src/main.rs:78-80` - one `ray` reused for every sample, zero-initialised accumulator: no jitter,
  `samples` times the cost but identical bytes.
- `src/vec3.rs:75-80` - `Div<f64> for Vec3` is `self * (1.0/divisor)`; `Colour = Vec3`
  (`src/vec3.rs:83`).
- `src/png.rs:43-45` - writer consumes `pixels[row * width..]`; matches render's top-first order.
- `src/main.rs:84-87` - `write!(...)?`, `flush()?`, `writeln!()?` all propagate; final newline
  terminates the one line.
- `src/main.rs:193-200` - `run` binds `io::stderr()` and passes it to `render`.
- `src/main.rs:203-206` - image bytes built in memory, written only via `fs::write`.
- `src/main.rs:232,239` - tests pass `&mut std::io::sink()`; `:234` centre pixel `z>0.9`; `:240`
  top-row sky `z>x`.
- `src/main.rs:127,129,132` - width/height min 2 and samples min 1, so the `width - 1`, `height - 1`
  and `/samples` divisions are safe.

## Out-of-scope observations

- `#[allow(dead_code)]` on `mod rng` (`src/main.rs:8`) predates the plan (base `e1293ef`); materials
  plan territory.
- `png.rs` stored-block final-bit logic and the PPM path were inspected only enough to confirm row
  order; C1 territory.
