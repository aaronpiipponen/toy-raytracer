# plan-a closing survey - 2026-12-06

Read-only closing survey of the materials plan. Branch `plan-a`, head
`c48ec9060633eb2f3f19dc27287924dfda3b145e`, worktree clean, cumulative range
`e180476..c48ec90`. Four independent `ops-scout` area returns were saved and one
independent `ops-scout` cross-checked every claim against the code; this note is written by
the orchestrator from those saved returns and the final render. The branch is the interim
side of the release design: PPM to standard output, `Vec<Colour>` render, private `to_byte`,
no command line, progress line or PNG writer.

## Remediation after acceptance (2026-12-06)

The user accepted the survey and approved two behaviour-neutral cleanups. Commit `1bbccc5` on
branch `plan-a` removes the stale `#[allow(dead_code)]` on `front_face` (F2) and changes
`the_top_row_is_sky` to render a 20x10 image at four samples instead of the full frame (F1). The
fast gate passes (12 tests, build, clippy, fmt, diff check) and the release render is byte-identical
to the accepted image. F1 and F2 are closed; F3 to F6 remain reported and were not fixed. The two
release documentation items are recorded in `docs-pass.md`.

## Confirmed findings

### F1 - Medium - the sky test renders a full frame to check one pixel
- Status: fixed in `1bbccc5`.
- Evidence: `src/main.rs:134-137` calls `render(WIDTH, HEIGHT, SAMPLES)` (200x100, 16
  samples, up to 50 bounces) and asserts only `pixels[0]`.
- Rule: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md:37` says rendering tests check a few
  pixels of a small image, never a whole image.
- Cross-check: confirmed. The test predates the plan (`e180476` called `render(WIDTH, HEIGHT)`
  once), but A3r changed the call to 16 samples and the bounce loop, so plan-a amplified its
  cost by roughly sixteen times plus scattering. Risk: the standard `cargo test` gate pays a
  full default render for one assertion, and the test drifts from the workspace rule.

### F2 - Low - stale `#[allow(dead_code)]` on `front_face`
- Status: fixed in `1bbccc5`.
- Evidence: `src/hittable.rs:16-17` still suppresses dead-code for `pub front_face`; the field
  is read in production at `src/material.rs:74` inside `Dielectric::scatter`.
- Contract: the A2r frozen contract (`done/A2r-adopt-the-face-side-hit-record.md:10`) says the
  allows last "until a material and a shape read them". The condition has fired. The adjacent
  `point` allow was correctly removed in the same change.
- Cross-check: confirmed. Risk: a suppression that now hides nothing would also hide a future
  loss of the only reader; it is drift from the frozen contract's intent.

### F3 - Low - two requirement branches have no covering test
- Evidence: no test exercises the 50-bounce black cut-off (`src/main.rs:25`, `:33-46`) or
  gamma 2 (`src/main.rs:101-103`), and no test selects the Schlick reflection branch
  (`src/material.rs:83-84`); the glass tests at `:188` and `:207` cover refraction and total
  internal reflection only.
- Requirements: items 1, 4 and 5.
- Cross-check: confirmed. Risk: an off-by-one in the bounce limit, a dropped gamma or a broken
  Schlick side can regress without a failing test. These are coverage gaps, not bloat.

### F4 - Low - scene metal absorption is sparsely sampled and untested at the scene's fuzz
- Evidence: `src/main.rs:70` uses fuzz `0.3`; `src/material.rs:49-52` absorbs only when the
  blurred reflection points into the surface, which for that sphere is an outer rim of about
  0.43 degrees against a pixel of about 0.63 by 0.9 degrees. The absorption tests use fuzz
  `0.0` and `1.0`, not `0.3`.
- Cross-check: confirmed, softened from "never" to "sparsely". Risk: requirement 3's absorption
  appears only as rare dark rim samples at 200x100; the code is correct and geometrically
  reachable, not dead.

### F5 - Low - two tests depend on the exact seeded draw
- Evidence: `src/material.rs:180-186` passes because seed 7's first accepted random unit vector
  has z about `-0.609` against a `0.001` geometric margin; `src/material.rs:188-205` passes
  because the first seed-7 draw `0.820` exceeds the Schlick reflectance `0.0421`.
- Cross-check: confirmed. Risk: a legitimate generator or draw-order change flips tests meant
  to prove material behaviour, and the metal test does not force absorption geometrically.

### F6 - Low - the sphere texture test pins an unconstrained longitude convention
- Evidence: `src/sphere.rs:113-114` asserts `u = 0.25` and `v = 0.5`; requirement 8
  (`docs/requirements.md:25-27`) fixes only latitude/longitude and the `0..=1` range, not the
  seam or origin. The `atan2(-z, x) + PI` choice at `src/sphere.rs:48` is one valid mapping.
- Cross-check: confirmed. Risk: the test pins a convention no material observes; it would
  block a legitimate texture-orientation change. Harmless while `u`/`v` are unread.

## Verified sound (no finding)

- The `min(1.0)` clamps at `src/material.rs:80,97` and the `1e-12` rejection bound at
  `:117` are needed: the ray-facing normal guarantees a non-negative cosine, rounding can
  exceed one at grazing incidence and produce NaN, and rejecting a near-zero vector avoids
  normalising the origin. The bounds are statistically neutral.
- The A2 contract's "one `rng.next_f64()` per scatter" is not violated: its "otherwise"
  scopes the draw to the non-TIR branch, exactly what `src/material.rs:83` short-circuits.
- The pure metal reflection cannot point into the surface under the ray-facing normal; only
  the fuzz term can, which matches the A2r contract and standard behaviour.
- One `Rng::new(SEED)` in `render` feeds the pixel jitter and every material bounce; jitter
  stays inside each pixel cell; gamma applies once; the scene holds the four spheres; no
  threading or `unsafe`; the only buffers are the pixel vector and the per-pixel accumulator.
- Materials are a single `Material` seam with three implementors, all used in the scene; no
  duplicate scatter path, no dead material code, no dependency.
- The single `HitRecord::new` constructor, ray-facing normal, `front_face`, sphere latitude/
  longitude mapping, `Rc` cloning and nearest-hit loop all match the frozen contracts.
- `u` and `v` have no product reader yet; their `#[allow(dead_code)]` is justified because
  requirement 8 mandates the fields and no texture material exists on this branch.
- Test budget: 8 test functions added across four phases (A1 3, A2r 2, A2 2, A3r 1), 1
  deleted, 6 changed; each phase under the three-test cap; 12 tests total. No bloat, no
  fixture that re-implements product behaviour, no byte maps or snapshots.
- `docs/requirements.md` is the forward contract; the README and `src/main.rs` header are
  accurate for this interim branch. The `src/vec3.rs:21` deferral in `docs-pass.md` is honest.

## Complexity, duplication and dead code

- Cosmetic only: black is built as `Vec3::new(0.0, 0.0, 0.0)` at `src/main.rs:40,46` and
  `Colour::new(0.0, 0.0, 0.0)` at `:89`; the four sphere tests at `src/sphere.rs:71-126`
  repeat the sphere construction; the texture test could fold into the near-surface test; the
  material test helper at `src/material.rs:130-140` clones a material its `scatter` never
  reads.
- `src/rng.rs:9` `seed.max(1)` guards the xorshift all-zero fixed point. Its only product
  caller passes 7, so it is unreachable today, but it is a one-line general-generator
  correctness guard, not plan-a machinery.
- No duplicate path, redundant check, stored record or receipt was added by plan-a.

## Documentation and release-pass items

- No permanent product doc is false on this interim branch.
- Latent, for the release after the output plan lands: `README.md:6` (`cargo run > image.ppm`)
  will be wrong once `cargo run` writes `render.png`; `AGENT-INSTRUCTIONS/LOCAL/gates.md:36`
  currently exits 0 without producing a file because this branch ignores arguments (the
  fallback at `:39` is correct today); `src/vec3.rs:21` already sits in `docs-pass.md`.
- These are workspace/release documentation items, not plan-a code defects.

## Rendered image

`~/.cargo/bin/cargo run --release > /tmp/opencode/survey-final.ppm` produced a 200x100 P3
image. It shows the red-brown diffuse centre sphere, the grey diffuse ground, the metal sphere
on the right and the glass sphere on the left over the white-to-blue sky gradient, with smooth
silhouettes and horizon and no black, striped or garbled pixels. The fine ground grain is
expected 16-sample Monte Carlo noise. This matches requirements 1 to 6 for the interim branch.

## Interim boundary and release merge

The branch keeps its interim contract: `render` returns `Vec<Colour>`, `main` writes PPM to
standard output, `to_byte` is private, and there is no command line, progress line or PNG
writer. The release merge resolves `src/main.rs` to
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md` (plan-c's `io::Result` signature,
progress line and CLI around plan-a's one seeded generator, jitter loop and gamma `to_byte`).
The release also applies `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` to the hit
record and shapes. No other file conflicts. The plan is not archived and `docs-pass.md` is not
cleared here.

## User review list

1. Accept the survey findings and the rendered image.
2. Approve two small cleanups before release: remove the stale `#[allow(dead_code)]` on
   `front_face` (F2), and make `the_top_row_is_sky` render a small image instead of the full
   frame (F1). Both are behaviour-neutral; recommended.
3. F3's coverage gaps (bounce limit, gamma, Schlick branch): recommended as a later hardening
   task, not this plan, because the plan's test budget is spent and they are gaps, not defects.
4. Add the two latent documentation items (README command after the output plan; `gates.md:36`)
   to `docs-pass.md` for the release. Recommended.
