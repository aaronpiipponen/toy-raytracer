# Closing survey - output plan

- **Date:** 2026-12-06
- **Surveyed range:** `e180476..9167690` on branch `plan-c`
- **Head surveyed:** `9167690`
- **Worktree:** clean at survey start

## Release merge resolution

The pair is `plan-a-A3+plan-c-Z1`; plan-c leads. The shared design is
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.

Plan-c makes no product change. C1 and C3 already provide the merged
`render(width, height, samples) -> io::Result<Vec<Colour>>`, the `\r<percent>%` progress line on
standard error, the terminating newline, `pub(crate) to_byte`, the PNG writer, the five command-line
options and the defaults `DEFAULT_WIDTH = 400`, `DEFAULT_HEIGHT = 200`, `DEFAULT_SAMPLES = 16` and
`DEFAULT_OUTPUT = "render.png"`.

Plan-a's A3 adds the jittered sample loop on branch `plan-a`: each pixel averages `samples` rays,
each sample draws `u` and `v` from one `Rng::new(SEED)` inside the pixel cell, and the same generator
feeds every material bounce. Plan-a's interim branch keeps `render(...) -> Vec<Colour>`, PPM on
standard output, its own `WIDTH`, `HEIGHT` and `SAMPLES` constants and a private `to_byte`.

At the release merge `src/main.rs` resolves to the shared target: the `io::Result` render signature,
one `Rng::new(SEED)` shared by jitter and bounces, the row progress line, `pub(crate) to_byte`, the
plan-c defaults, and `SEED` plus `MAX_BOUNCES` from plan-a. Plan-a's `WIDTH`, `HEIGHT` and `SAMPLES`
constants are dropped. `tests/cli.rs` stays as plan-c wrote it. In `src/main.rs`,
`the_top_row_is_sky` and the A3 determinism test `rendering_twice_with_the_same_seed_gives_the_same_pixels`
are adapted to the `io::Result` return with `.expect("render the scene")`.
`the_center_pixel_shows_the_sphere_facing_the_camera` does not survive.

The release-merge obligation: merge the two branches, resolve `src/main.rs` to that target, and keep
every other file from its owning plan. No other file conflicts.

## Survey findings

Not written yet; the closing survey (Z1) appends its sections around this one and keeps it intact.
