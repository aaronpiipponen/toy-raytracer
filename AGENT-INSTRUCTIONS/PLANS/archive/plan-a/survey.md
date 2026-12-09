# Closing survey - plan-a (materials)

- **Date:** 2026-12-09.
- **Branch:** `plan-a`, head `8e80e69`, range `e180476..8e80e69`.
- **Scope surveyed:** the materials module and the scene's materials; the hit record and the spheres
  that carry it; the render loop, its 50-bounce limit, gamma 2 output, the samples-per-pixel average
  and the seeded generator; the final rendered image; and the tests, docs, repository rules and plan
  state this plan produced.

## Method

Four independent read-only `ops-scout` area reports (materials; hit record and shapes; render loop
and final image; tests, docs, scope and plan conformance), run in parallel, then one independent
read-only cross-check scout that verified every claim against the files and looked for what the
areas missed. The orchestrator fixed the one documentation drift, wrote this note from the saved
returns and reran the fast gate.

## Verification evidence

- Fast gate at `8e80e69`, worktree clean: `cargo build`; `cargo test` (12 tests, all pass);
  `cargo clippy -- -D warnings`; `cargo fmt --check`; `git diff --check`.
- Rendered-image gate: `cargo run --release` twice writes byte-identical `P3` images (239,872 bytes
  each) of `200 100`; the image opens and shows a sky gradient, a matte grey ground, a matte
  red-brown centre sphere, a grey metal sphere on the right and a glass sphere left of centre whose
  interior refracts the horizon and ground.
- Repository invariants: `Cargo.toml` has no dependency; no `unsafe`; rendering is single-threaded;
  every random draw comes from the one `Rng` seeded with `SEED = 7`.
- Test budget: three phases added 3, 3 and 2 test functions and deleted 1, each phase within the
  three-function cap.

## Result

Requirements 1 to 6 and 14 are met on this branch:

- Every object carries a material; a hit scatters by it for up to 50 bounces and a limit ray is
  black (item 1).
- Lambertian scatters around the normal and attenuates by its albedo (item 2).
- Metal reflects about the normal with its fuzz and absorbs an inward reflection (item 3).
- Glass refracts by Snell's law, reflects on total internal reflection and chooses reflection by
  Schlick, without attenuation (item 4).
- Each pixel averages 16 jittered samples, sharing one seeded generator, with gamma 2 output
  (items 5 and 6).
- The scene shows the four intended objects, and the image was inspected.

The geometry and output plans are already merged into `main` (`557d352`), so this plan's release
merges the materials work into that combined tree, applying the shared design.

## Findings and disposition

Corrected in this survey: the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` still said
`material.rs` held only the diffuse and metal materials; it now names the glass material too. No
product code changed.

Recorded for the release (details in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md` and the
`docs-pass.md` release-merge section):

- `Dielectric::scatter` derives `entering` from the outward normal this branch carries. After the
  geometry plan's ray-facing `normal` and `front_face` land, it must switch to `hit.front_face`
  with `normal` always `hit.normal`; otherwise glass exit refraction and total internal reflection
  silently stop being reachable.
- `Sphere::hit` must adopt plan-b's `HitRecord::new(ray, t, point, outward_normal, u, v, material)`
  construction, keeping both plans' sphere assertions, and plan-b's `Plane` and `Triangle` gain a
  material so every object still has one.

Left for the release and already in `docs-pass.md`: the stale `gates.md` fallback sentence, plus the
two merge items above. The `src/vec3.rs` plan-reference comment this plan carried on its branch is
already gone from `main`, because the geometry plan removed it when it landed (`557d352`).

Known limitations, left unchanged (no requirement is broken):

- **The 50-bounce black limit and the gamma-2 encode have no direct test.** They are proven by the
  rendered-image gate and every material and sampling test that passes through the loop. A
  bounce-limit test would need a test-only material whose scattering never resolves, and a gamma
  test would test the private `to_byte`; both are outside what this plan's test rules allow.
- **Edge jitter reaches just outside the viewport.** The first and last row and column can sample up
  to half a pixel outside `0..1`, but every sample stays inside its own pixel cell, which is what
  requirement 5 asks; clamping is explicitly out of scope.
- **`Metal`'s fuzz is a documented precondition, not validated.** `Metal::new` and the doc state
  `0..=1` and every caller passes an in-range value; adding a check would be a defensive layer the
  plan forbids.
- **The `Hittable` doc says `t_min..t_max` while the code rejects both ends.** This wording predates
  the plan; tightening it is optional and not this plan's change.
- **Some tests assert exact floating-point vectors.** They are deterministic on this tree and pin
  the refraction and reflection math; they would need updating if that math is ever reworked.

## User review

Nothing needs a user decision to keep the result correct. The two release-merge items are
implementation work already recorded for the release; the known limitations are deliberate and none
is a defect. The remaining user step is accepting this survey and the rendered image.
