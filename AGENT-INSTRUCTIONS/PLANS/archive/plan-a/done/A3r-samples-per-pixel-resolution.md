## Phase A3r - Samples per pixel resolution

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `c48ec90` on branch `plan-a` (base `01abb33`).

**Frozen contract:**
- `src/main.rs` holds `const SAMPLES: usize = 16;` after `const MAX_BOUNCES: usize = 50;`.
- `render` is `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` on this interim
  branch. It creates one `Rng::new(SEED)` with `SEED = 7`, and for each pixel accumulates `samples`
  calls to `ray_colour(&camera.ray(u, v), &world, &mut rng)` where
  `u = (column as f64 + rng.next_f64()) / width as f64` and
  `v = (row as f64 + rng.next_f64()) / height as f64`, then pushes `colour / samples as f64`.
  The same generator feeds the pixel jitter and every material bounce.
- `main` calls `render(WIDTH, HEIGHT, SAMPLES)` and writes the result with `write_ppm` to standard
  output. The scene, camera, materials, bounce loop, gamma and `to_byte` visibility are unchanged.
- Tests: `src/main.rs` `the_top_row_is_sky` renders a 20 by 10 image at four samples with its
  assertion unchanged (shrunk from the full frame after the closing survey), and
  `rendering_twice_with_the_same_seed_gives_the_same_pixels` calls `render(20, 10, 4)` twice and
  asserts the pixel vectors are equal. Test budget: 1 added, 0 deleted.
- `docs/requirements.md` item 5 states this behavior, so no documentation page changed.
- The branch stays interim: `Vec<Colour>` return, PPM on standard output, private `to_byte`, no command
  line, no progress line, no PNG writer and no plan-c symbol. At the release merge `src/main.rs`
  resolves to the target in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.
- The held A3 phase is satisfied by this phase. A3 has no separate implementation, test or phase file.
