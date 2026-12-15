# Closing survey - plan-a (materials), 2026-12-16

Scope surveyed: `e180476..da01a47` on branch `plan-a` (A1 `a107e6b`, A2 `88f82a1`, A3 `da01a47`).
Method: four independent read-only `ops-scout` area passes in parallel (materials seam; hit record
and shapes; render loop and sampling; tests, docs and gates), then one independent cross-check
scout over all findings, then this note by the orchestrator. No remediation phase is proposed:
the cross-check confirms no in-scope defect.

## Verdict per area (cross-checked)

- **Materials seam - clean.** `Material::scatter` returns `Option<(Colour, Ray)>`
  (`src/material.rs:10`); `Lambertian` scatters `normal + random_unit_vector` with its albedo
  (`src/material.rs:26-27`, requirement 2); `Metal` reflects about the normal plus fuzz, unclamped,
  and returns `None` when the reflection points into the surface (`src/material.rs:45-51`,
  requirement 3); `Dielectric` derives entering/leaving from the outward normal and ray direction,
  refracts by Snell, reflects on total internal reflection or by Schlick, and never attenuates
  (`src/material.rs:69-98`, requirement 4). All randomness flows through the one seeded `Rng`
  (`SEED = 7`, `src/main.rs:24,81`; requirement 6). One shared `reflect`, one
  `random_unit_vector`; no duplication or special-casing in the loop.
- **Hit record and shapes - clean.** `HitRecord` carries `Rc<dyn Material>` and no longer derives
  `Copy` (`src/hittable.rs:11-16`); `HittableList::hit` borrows the nearest hit
  (`src/hittable.rs:39`) preserving nearest-hit semantics (ties keep the first object found);
  `Sphere` clones its material onto records (`src/sphere.rs:49`) and the outward normal is
  unchanged (`src/sphere.rs:48`). `src/ray.rs`, `src/vec3.rs` and `Cargo.toml` are untouched in
  the range; no `unsafe`, no threading, no dependency.
- **Render loop and sampling - clean.** Up to 50 bounces, black on absorption and at the limit,
  attenuation multiplied per bounce (`src/main.rs:25,32-44`; requirement 1); the sky gradient
  lives in exactly one place (`src/main.rs:47-50`); one `Rng::new(SEED)` per render with a fixed
  draw order (rows descending, columns ascending, samples in order, u draw then v draw; scatter
  draws interleave deterministically); jitter lands inside each pixel cell
  (`src/main.rs:87-88`); samples are averaged in linear colour before gamma 2 in `to_byte`
  (`src/main.rs:91,97-99`); `main` passes the default 16 (`src/main.rs:26,121`; requirement 5).
  Scene: diffuse centre sphere and ground, metal sphere right (fuzz 0.3), glass sphere left
  (index 1.5), all resting on the ground (`src/main.rs:54-73`).
- **Tests, docs and gates - clean.** Test budget respected in every phase (A1 +3/−1, A2 +3,
  A3 +2 with one adapted; cap 3 new per phase, REPO-RULES §3a); 12 tests at head. `Cargo.toml`
  has no dependencies. `README.md`, `docs/requirements.md` items 1–6 and the repository map in
  `AGENT-INSTRUCTIONS/LOCAL/project.md` are accurate for what this plan built; items 7–13 remain
  the geometry and output plans' scope. The sole plan-referencing permanent comment
  (`src/vec3.rs:21`) is pre-existing, untouched by this plan, and already logged in
  `docs-pass.md` for the release.

## Closing gate run (orchestrator, at `da01a47`)

- `~/.cargo/bin/cargo test` - 12 passed, 0 failed.
- `~/.cargo/bin/cargo build` - ok.
- `~/.cargo/bin/cargo clippy -- -D warnings` - ok.
- `~/.cargo/bin/cargo fmt --check` - ok.
- `git diff --check e180476..HEAD` - clean; worktree clean; 3 commits on `plan-a`.
- Rendered image: two `cargo run --release` PPMs byte-identical (`cmp` clean); converted PNG
  viewed and saved as `findings/sv-render-2026-12-16.png`. It shows the sky gradient, the speckled
  grey ground, the matte red centre sphere, the small metal sphere at the right edge (partly
  behind the centre sphere from this camera), and on the left the glass sphere as a pale oval with
  the ground/sky bent through it. Fine speckle on the ground remains at 16 samples - expected for
  the prescribed averaging; no black sphere, no normal-gradient colours.

## User-review list (no remediation proposed; decisions for acceptance)

1. Low-risk test-coverage gaps, accepted for a hobby project unless the user wants them closed:
   bounce-limit black path, metal fuzz > 0, a forced Schlick-reflection case, jitter bounds and
   gamma isolation have no direct unit tests; sphere tests never assert that `hit.material` is the
   sphere's material (verified by reading, `src/sphere.rs:49`).
2. Forward couplings owned by later plans, recorded from this survey:
   - `Dielectric` derives front/back from the outward normal (`src/material.rs:69`); when the
     geometry plan flips normals to always face the ray, glass must change with it (already a
     carry-over in `full-plan.md`, and the subject of the autonomous decision in
     `autonomous-decisions.md`).
   - Unvalidated inputs become reachable only when the output plan's CLI lands: metal fuzz range,
     refractive index, and `samples_per_pixel = 0` (would divide by zero at `src/main.rs:91`;
     today unreachable - the only caller passes 16). The output plan's `--samples` handling must
     reject 0.
3. `src/vec3.rs:21` plan-referencing comment: already in `docs-pass.md`, to be cleared at release.
4. Final rendered image (`findings/sv-render-2026-12-16.png`) for the user's acceptance, as the
   plan's cleanup section requires.

## Recommendation

Accept the survey as-is. No survey remediation phase is needed for plan-a scope. SV moves to done
once the user accepts this note (acceptance ask to the driver, per the run brief); REL remains a
separate release session.
