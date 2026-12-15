# Closing survey — plan-a (materials), 2026-12-16

Scope surveyed: the whole plan diff `e180476..f85d9a1` (A1, A2r, A2, A3r, A3), plus the one-line
survey fix at `e5e9741` noted below. Method: four parallel read-only area scouts (materials seam;
hit record & shapes; render loop & sampling; tests & docs), then one cross-check scout verifying
every claim against the tree. The orchestrator ran the final gates and rendered image.

## Verification run by the orchestrator

- `cargo build`, `cargo test` (13 passed), `cargo clippy -- -D warnings`, `cargo fmt --check`,
  `git diff --check` — all pass at `f85d9a1` (requirement 14).
- Rendered image (`cargo run --release`, 200×100, 16 samples): sky gradient, grey ground, matte
  red centre sphere, small metal sphere right, glass sphere left showing the scene through it;
  smooth edges, no black or corrupted regions. Image viewed by the orchestrator.

## Verdict: no blocking defect

Materials (requirements 1–4, 6), the shared hit-record shape (requirement 7, sphere part of 8),
and the render loop (requirements 1, 5, 6; pinned draw order, one seeded generator, gamma 2,
50-bounce limit) all match the frozen phase contracts and both shared designs. Per-phase test
budgets stayed within the cap of 3 new functions. `Cargo.toml` gained no dependency; no `unsafe`.

## Findings and recommendations (for the user's acceptance)

Fixed during the survey (small, checked; no delta survey needed):

- `the_top_row_is_sky` rendered the full 200×100×16 image, against the domain rule that rendering
  tests check a few pixels of a small image. The full-size form pre-dates this plan; adapted to
  `render(8, 4, 16)` at `e5e9741`, all 13 tests pass. `docs-pass.md` item 2's quoted gates.md
  sentence was corrected to the fallback sentence actually present.

Left for the user to accept or send to a remediation phase:

1. **Test coverage gaps** (each phase was capped at 3 new tests): no direct unit test of gamma 2
   in `to_byte`, of the 50-bounce limit returning black, of metal fuzz > 0, of Schlick reflection
   without total internal reflection, or of sphere pole/seam (u, v). Renders exercise these paths.
   Recommendation: accept — or order one small remediation phase adding at most 3 tests.
2. **Weak averaging test**: `render_averages_the_requested_number_of_samples` proves the sample
   count changes the image, not that colours are averaged (returning only the last sample would
   pass). Recommendation: accept as a parameter-effect proof, or rename it to say so.
3. **Latent edges, deliberately unguarded** (frozen contracts excluded these guards): a
   diffuse scatter direction could in principle cancel to near-zero; the sphere `acos` argument
   is unclamped near poles; `render` accepts `samples = 0` or width/height 1. None is reachable
   with the fixed scene/seed or this branch's callers; samples/dimension validation belongs to
   the output plan's CLI at the release merge. Recommendation: accept as-is (merge-watch item).
4. **Test fixture repetition**: six material tests repeat an 8-line `HitRecord::new` construction.
   Cosmetic only. Recommendation: accept.
5. **Docs items already carried for the release** in `docs-pass.md`: the `src/vec3.rs:21`
   plan-reference comment, the gates.md fallback sentence, and confirming the `project.md`
   repository map (its `material.rs` entry should add glass; `plane.rs`/`triangle.rs`/`aabb.rs`
   entries arrive from the other plans at the merge).

## Cross-check corrections to scout claims

- A3r added 2 tests and deleted 0 (not −1); A1 net was +2 (3 added, 1 deleted). Within-cap
  conclusion unchanged.
- Duplicated test fixtures span 8 lines each, not ~17.
- "Docs accurate" holds for the materials scope (items 1–6); items 7–13 describe the finished
  merged program and are not on this branch by design.
