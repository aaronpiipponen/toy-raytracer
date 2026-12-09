# Survey cross-check (2026-12-09)

The single independent read-only cross-check of all four area returns, range `e180476..c55141a`
(plus the survey's later comment commit `3b9d8ff`).

## Answer

The four returns are substantively correct about plan-a HEAD: materials math, `HitRecord`/`Sphere`,
render loop/sampling, determinism, test accounting, and requirements items 1-6 plus README all check
out. The corrected carry-over is present in all three named files and is accurate for the glass-normal
reconciliation; glass at HEAD still works with the outward normal. The invariants scout's drift claim
is stale (the files were corrected after its finding was written). The cross-check found two release
seams the four returns missed: B1's `HitRecord::new`/tests omit the `material` field plan-a adds, and
no A2 test exercises leaving refraction. No code defect exists at HEAD.

## Claim verdicts (summary)

- Materials: every math and behavior claim CONFIRMED with `src/material.rs` and `src/main.rs`
  evidence. The only WRONG statement was the unqualified "no plan references in permanent comments";
  `src/vec3.rs:21` is one, correctly noted as out-of-scope. Two minor doc nits CONFIRMED (Dielectric
  doc omission; unvalidated fuzz precondition).
- Record and render: every claim CONFIRMED (`src/hittable.rs:11-16,39`, `src/sphere.rs:10-23,45-50`,
  `src/main.rs:25,33-46,55-74,79-100`), including the 0.9354 distance, ground contact at y=-0.5,
  jitter bounds, and byte-identical renders (md5 `e23d28dc0c4daa7af63b6701e499e0a9`).
- Tests and docs: the accounting table CONFIRMED exactly (5 -> 12 tests; A1 3 added/1 deleted, A2 3
  added, A3 2 added/1 adapted); no private-helper or wording tests; requirements 1-6 and README
  accurate; `src/vec3.rs:21` is the only plan reference and is deferred in `docs-pass.md`. "Three
  metal/glass tests" was WRONG as a count (five), and "repository map all match" was overstated
  (`project.md:5`'s "command line" is forward-looking).
- Invariants: no dependency, no `unsafe`, single-threaded, one seeded RNG, deterministic, four linear
  commits on `plan-a` touching only `src/`, clean tree, ignored workflow tree - all CONFIRMED. Its "only
  drift is the carry-over" and "only A2's inside-hit test" statements are WRONG/stale because the
  carry-over was corrected.
- Corrected carry-over: present in `full-plan.md`, `phases/done/A2-glass.md` and
  `autonomous-decisions.md`, accurate and sufficient for the glass normal, and glass at HEAD works. It
  is NOT sufficient for the whole `HitRecord` merge (see missing findings).

## Missing / contradictory findings

**MISSING - B1's constructor does not carry plan-a's `material` field.** Plan-a HEAD's `HitRecord`
has `pub material: Rc<dyn Material>` (`src/hittable.rs:11-16`) and `Sphere::new` takes a material
(`src/sphere.rs:17-23,45-50`). B1's `HitRecord::new` is `new(ray, t, point, outward_normal, u, v)`
and returns a record without `material` (`plan-b B1:78-83,110`). B1 also says "No other file reads or
builds `HitRecord`" (`plan-b B1:130`), but plan-a has six `HitRecord { ... }` literals in
`src/material.rs` tests and `main.rs:35` reads `hit.material`; B1's test snippets also use the
two-argument `Sphere::new` (`plan-b B1:158-159`). The release must extend the constructor, clone the
material in `Sphere::hit`, update the six material-test literals and pass materials in the sphere
tests. None of the four returns names this seam.

**MISSING - the A2 tests cannot detect a failure to drop the leaving flip.** The only leaving-hit
test is the TIR test, which checks reflection; `reflect` is sign-invariant. The entering-refraction
and grazing-Schlick tests are front-face hits. A merge that switched to `front_face` but kept
`let normal = if entering { hit.normal } else { -hit.normal };` would still pass all 12 tests; only
leaving refraction would be wrong. The release must inspect the merged `Dielectric` directly or add a
leaving-refraction check (a new test needs the user's approval because A2 used its cap).

## Contradictions within the returns

- Materials "no plan references in permanent comments" vs its own `src/vec3.rs:21` note.
- Tests "repository map all match" vs its own `project.md:5` note.
- Invariants "only drift is the carry-over" vs the corrected files and its own `project.md` note.
- Tests "three metal/glass tests" vs five actual tests (`src/material.rs:153,175,199,217,238`).

## Minor / out-of-scope

- `src/hittable.rs:19` documents `t_min..t_max` while `Sphere::hit` excludes both endpoints;
  pre-existing, not plan-a's diff.
- `src/material.rs:61` omitted grazing Schlick reflection (fixed during the survey).
- `project.md:5` "command line" and `main.rs:1` PPM-vs-PNG are the output plan's seams.
- plan-b records no carry-over and B1's current state assumes normal-colouring `main.rs`; real for the
  merge, outside plan-a's code.

## Unknowns

- The final image was not independently visually inspected by the cross-check; two HEAD renders are
  byte-identical and the glass branches are tested.
- Plan-b B1 is not implemented, so the merged code cannot be compiled here; the constructor/material
  seam is inferred from B1's specification and plan-a HEAD.

## Overall verdict

PASS on plan-a HEAD code and test accounting; PASS on the corrected carry-over for the glass normal,
but not sufficient for the full `HitRecord` merge. The invariants drift bullet is resolved/stale. The
`HitRecord` material/constructor seam and the leaving-refraction verification gap must be recorded as
release carry-overs; no code defect at the tested head.
