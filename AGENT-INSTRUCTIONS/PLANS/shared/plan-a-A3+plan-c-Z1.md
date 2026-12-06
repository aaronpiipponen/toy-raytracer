# Shared design: plan-a A3 + plan-c Z1

Pair: `plan-a-A3+plan-c-Z1`. Leader: plan-c. Settled by both orchestrators.

The overlap is `render` and `to_byte` in `src/main.rs`. Plan-c's C1/C3 are landed on `plan-c` and
fix the output side: the sampled render signature with a standard-error progress line, the command
line, the PNG writer and the file output. Plan-a's A1/A2/A2r are landed on `plan-a` and fix the
materials side: materials, the bounce loop, gamma output and one seeded generator; A3 (not yet
implemented) adds the jittered sample loop. The merged code is their union.

Neither branch takes the other's commits. Plan-a implements A3 as its phase file says on its own
branch, in its own interim state. The release merges both branches and resolves `src/main.rs` to the
target below; no other file conflicts.

## Target shared code (after the release merge)

`src/main.rs`:

```rust
fn render(width: usize, height: usize, samples: usize) -> io::Result<Vec<Colour>>
```

- One `Rng::new(SEED)` is created in `render` and shared by the pixel jitter and every material
  bounce, as plan-a's A1/A3 contract requires.
- Each pixel averages `samples` rays. For each sample, `u` and `v` are drawn from
  `rng.next_f64()` inside the pixel cell exactly as plan-a's A3 specifies; `ray_colour` takes the
  same generator.
- After each row's columns are finished, `render` writes `\r<percent>%` to `io::stderr()`, where
  `percent` is `(height - row) * 100 / height`, and propagates a write failure with `?`. After the
  last row it writes one newline. This is plan-c's C3 contract.
- It returns `Ok(pixels)`.
- `to_byte` is plan-a's gamma-2 `channel.clamp(0.0, 1.0).sqrt()` version, kept `pub(crate)` so
  `src/png.rs` shares it.

`run`, `parse_args`, `resolve_format`, `Settings`, the PNG writer, the progress line and the README
stay plan-c's. The default constants are plan-c's `DEFAULT_WIDTH = 400`, `DEFAULT_HEIGHT = 200`,
`DEFAULT_SAMPLES = 16` and `DEFAULT_OUTPUT = "render.png"`; `SEED` and `MAX_BOUNCES` stay plan-a's.
Plan-a's `WIDTH`, `HEIGHT` and `SAMPLES` constants are dropped at the merge.

Tests:

- `tests/cli.rs` stays exactly as plan-c wrote it; it is format-level and scene-independent.
- In `src/main.rs`, plan-a's post-A1 `the_top_row_is_sky` and A3
  `rendering_twice_with_the_same_seed_gives_the_same_pixels` stay, adapted to the `io::Result`
  return with `.expect("render the scene")`. `the_center_pixel_shows_the_sphere_facing_the_camera`
  does not survive: plan-a's A1 deleted it and its assertion does not hold with materials.

## What each plan does

- **plan-c:** no product change. C1/C3 already provide the merged render signature, the progress
  line and the command line. Its Z1 resolution phase records this design and the release-merge
  obligation in the closing survey note only.
- **plan-a:** implement A3 exactly as its phase file says on the `plan-a` branch (interim
  `render(width, height, samples) -> Vec<Colour>`, PPM to standard output, gamma `to_byte`). At the
  release merge, `src/main.rs` resolves to the target above.
