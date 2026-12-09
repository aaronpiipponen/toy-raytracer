# Survey area: materials module (2026-12-09)

Read-only ops-scout return for the plan-a closing survey, range `e180476..c55141a`.

## Answer

The materials seam is correct and complete against requirements items 1-4 and the plan's binding
rules. The glass math is right in every respect checked: the entering/leaving test is the sign of
`ray_in.direction.dot(hit.normal)` against the outward normal with a flipped local normal on leaving,
the ratio is `1/n` entering and `n` leaving, TIR is `ratio*sin_theta > 1.0`, Schlick is evaluated only
when TIR did not short-circuit, and reflection returns white attenuation. The `refract` path is only
reached when `cannot_refract` is false, so `1 - r_out_perp.dot(r_out_perp) >= 0` and it cannot produce
NaN (up to a measure-zero rounding edge exactly at the critical angle). Diffuse scattering
(`normal + random_unit_vector`, always Some/albedo) and metal (unit direction reflected, fuzz-scaled
random offset, `<= 0` absorbs) match the contracts. No dead code, no second path, no plan references in
permanent comments, and all 12 tests pass (`cargo test`). Only minor documentation/robustness nits
below; no defects or drift.

## Evidence

- `src/material.rs:14` - trait returns `Option<(Colour, Ray)>`; render loop reads only the trait
  (`src/main.rs:35`).
- `src/material.rs:30-33` - Lambertian scatters along `normal + random_unit_vector` and always returns
  albedo.
- `src/material.rs:50-58` - Metal reflects the unit direction, adds fuzz-scaled unit vector, absorbs
  when `scattered.dot(normal) <= 0.0`, else albedo.
- `src/material.rs:75-81` - entering test `ray_in.direction.dot(hit.normal) < 0.0`; local normal
  flipped when leaving; ratio `1/n` entering, `n` leaving.
- `src/material.rs:83-85` - `cos_theta = (-unit).dot(normal).min(1.0)`,
  `sin_theta = sqrt(1-cos^2)`, TIR `ratio*sin_theta > 1.0`.
- `src/material.rs:86-91` - `cannot_refract || reflectance(...) > rng.next_f64()`; short-circuit means
  the RNG is drawn only when TIR did not decide, matching A2.
- `src/material.rs:92` - white attenuation `Colour::new(1.0,1.0,1.0)`.
- `src/material.rs:100-105` - refract uses eta*(u+n*cos) - n*sqrt(1-|perp|^2); only reachable when
  `1-|perp|^2 >= 0`.
- `src/material.rs:107-110` - Schlick `r0 + (1-r0)(1-cosine)^5`, `r0 = ((1-ratio)/(1+ratio))^2`.
- `src/material.rs:112-124` - rejection-sampled unit vector shared by diffuse and metal, all draws
  from the passed `Rng`.
- `src/main.rs:25,33-45` - `MAX_BOUNCES = 50`; black on absorption/limit, sky on miss.
- `src/main.rs:16,73` - `Dielectric` imported and glass sphere at `(-0.85,-0.25,-1.3)`, radius 0.25,
  index 1.5.
- `cargo test --quiet` -> 12 passed, 0 failed.
- `git diff --stat e180476..c55141a` -> only `hittable.rs`, `main.rs`, `material.rs`, `sphere.rs`
  changed; no plan references in those permanent comments.

## Findings by severity

- **Defect / drift:** none.
- **Minor (documentation):** `src/material.rs:61` - `Dielectric` doc says it "reflects at total
  internal reflection" but omits that it also reflects at grazing angles via Schlick (the ordinary
  reflection path). Incomplete, not a misstatement of the implemented behavior; the trait and inline
  math are the authority.
- **Minor (robustness, acceptable for the fixed scene):** `src/material.rs:36,43-45` - doc promises a
  fuzz "in 0..=1" but `Metal::new` neither validates nor clamps it; the only caller uses `0.3`
  (`src/main.rs:68`). The A1 contract explicitly leaves values as scene literals, so this is not a
  violation, just an unguarded precondition.
- **None / theoretical:** `src/material.rs:85,103` - a value of `ratio*sin_theta` within a few ulps
  below 1 could make `1 - r_out_perp.dot(r_out_perp)` a tiny negative in `refract`. It is the standard
  form, cannot occur at the scene's index 1.5 except at a knife-edge angle, and guarding it would be
  speculative per the repo's robustness rule.

## Out-of-scope observations

- `src/vec3.rs:21` - permanent comment `// For the triangle normals the geometry plan adds.` is a plan
  reference in source; pre-existing (vec3.rs is not in this plan's diff range), so not this plan's
  change.
- `src/main.rs:1` - module doc says output is "standard output as a PPM image"; requirement item 11
  wants PNG by default. This is the output plan's seam, explicitly out of this plan's scope per
  `full-plan.md:7`, noted only for completeness.
