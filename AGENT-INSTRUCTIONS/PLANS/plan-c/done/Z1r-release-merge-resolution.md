## Phase Z1r - Release merge resolution

**Status:** done.
**Gate level:** minimal.
**Frozen at:** plan revision `9167690` on branch `plan-c` (surveyed range `e180476..9167690`).

**Frozen contract:**
- The closing survey note `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-06.md` carries its dated header and a `Release merge resolution` section recording pair `plan-a-A3+plan-c-Z1`, the shared design `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`, and the release-merge obligation.
- Plan-c makes no product change for this pair. C1 and C3 already provide `render(width, height, samples) -> io::Result<Vec<Colour>>`, the standard-error `\r<percent>%` progress line and its terminating newline, `pub(crate) to_byte`, the PNG writer, the five command-line options and the defaults 400 by 200, 16 samples and `render.png`.
- Plan-a implements A3 on its branch in its interim state: `render(...) -> Vec<Colour>`, PPM on standard output, its own `WIDTH`, `HEIGHT` and `SAMPLES` constants and a private `to_byte`, with one `Rng::new(SEED)` shared by the jitter and every material bounce.
- At the release merge, `src/main.rs` resolves to the shared target: the `io::Result` render signature, one `Rng::new(SEED)` shared by jitter and bounces, the row progress line, the `pub(crate)` gamma `to_byte`, plan-c's defaults, and `SEED` plus `MAX_BOUNCES` from plan-a. Plan-a's `WIDTH`, `HEIGHT` and `SAMPLES` constants are dropped. `tests/cli.rs` stays as plan-c wrote it. `the_top_row_is_sky` and `rendering_twice_with_the_same_seed_gives_the_same_pixels` are adapted to the `io::Result` return with `.expect("render the scene")`; `the_center_pixel_shows_the_sphere_facing_the_camera` does not survive.
- The release-merge obligation: merge the two branches, resolve `src/main.rs` to that target, and keep every other file from its owning plan. No other file conflicts.
- No product, test, configuration or permanent documentation file changed. `docs-pass.md` gains no entry and keeps its rendered-image fallback item for the release.
- Z1 remains the note's only survey writer: it keeps the `Release merge resolution` section intact and writes its findings, cross-check verdicts and evidence render around it.
- Test budget: 0 test functions added, 0 changed, 0 deleted. No cargo gate was run because no code changed.
