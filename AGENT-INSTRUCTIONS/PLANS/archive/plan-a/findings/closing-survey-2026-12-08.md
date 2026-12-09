# Materials plan - closing survey, 2026-12-08

- **Revision surveyed:** `1c005e7e59d3c0250ad567265ace8e98b8b0fc23` on branch `plan-a`, clean tree.
- **Scope:** everything this plan added or changed: `src/material.rs`, the material-carrying hit
  record and the sphere seam in `src/hittable.rs` and `src/sphere.rs`, the bounce loop, gamma,
  sampling, the scene and the seeded randomness in `src/main.rs` and `src/rng.rs`, the tests, and
  the permanent docs. Plan-b and plan-c code is out of scope and only appears where the shared
  workspace files name it.
- **Method:** four independent read-only `ops-scout` area surveys run in parallel (materials;
  record and sphere; render, sampling and randomness; tests and docs), then one independent
  read-only `ops-scout` cross-check that re-opened every citation. The cross-check returned 54
  CONFIRMED labels, no UNSUPPORTED claim and no material correction; only two imprecise citations
  and two wording nuances were corrected in this note. Nothing was fixed in this phase.

## Requirement verdicts

1. **Every object has a material; attenuation times the scattered colour up to 50 bounces; the
   limit is black - holds.** `Material::scatter` returns the attenuation and the scattered ray, or
   `None` for absorption (`src/material.rs:9-12`); all three materials start the scattered ray at
   the hit point (`src/material.rs:28,51,86`); the loop composes the colour and returns black on
   absorption and after 50 scatterings (`src/main.rs:33-45`).
2. **Diffuse scatters randomly around the normal and attenuates by its albedo - holds.**
   `hit.normal + random_unit_vector`, attenuation `self.albedo`, always `Some`
   (`src/material.rs:26-29`).
3. **Metal reflects about the normal, blurred by fuzz in 0..=1, and absorbs a reflection into the
   surface - holds.** Unit reflect, plus fuzz times a random unit vector, absorbed when the result
   has a non-positive dot against the normal; fuzz is deliberately unclamped
   (`src/material.rs:46-52`); the scene uses 0.3 (`src/main.rs:69`).
4. **Glass refracts by Snell's law, reflects on total internal reflection, chooses by Schlick
   otherwise, and does not attenuate - holds.** Face side from the outward normal and the ray,
   ratio 1/n entering and n leaving, the TIR test before the Schlick draw so a TIR ray consumes no
   random value, and attenuation (1,1,1) always (`src/material.rs:71-86,94-105`).
5. **Each pixel averages a configurable number of jittered samples (default 16) with gamma 2 -
   holds.** `u` and `v` are jittered strictly inside the pixel and averaged, the program passes
   `SAMPLES = 16`, and gamma 2 is applied once when a channel becomes a byte
   (`src/main.rs:24,81-98,100-102`).
6. **All randomness comes from the seeded generator with a fixed seed - holds.** One
   `Rng::new(7)` is created in `render` and threaded through every pixel and every material draw;
   no other random source or time source exists (`src/main.rs:25,84,92,37`; `src/rng.rs:7-22`).
14. **Quality gates - holds on the recorded and static evidence.** Twelve test functions exist
   (`src/main.rs`, `src/material.rs`, `src/sphere.rs`, `src/rng.rs`); `Cargo.toml` has no
   dependency, `src/` has no `unsafe`, and the only dead-code allowance is `Vec3::cross`
   (`src/vec3.rs:22`). The A3 receipt recorded all gates passing at this revision; the survey did
   not rerun them, and no code changed since.

## Findings by area

### Materials (`src/material.rs`)

1. The trait shape and all three material behaviors match requirements 1 to 4 and the frozen
   contracts. **CONFIRMED** (`src/material.rs:9-12,26-29,46-52,71-86`).
2. Total internal reflection consumes no random value because the choice short-circuits before the
   draw. **CONFIRMED** (`src/material.rs:80-82`).
3. All draws come from the passed generator; `reflect` and `random_unit_vector` are shared by the
   materials that need them, with no second reflection or refraction expression. **CONFIRMED**
   (`src/material.rs:27,46,47,81,82,107-119`; `src/vec3.rs:35-37`).
4. The only conditional guards are the two `min(1.0)` cosine clamps and the two-sided rejection
   bound `len_squared > 1e-12 && len_squared <= 1.0`; they are required for mathematically correct
   results, not speculative defenses. **CONFIRMED** (`src/material.rs:78,95,115`).
5. Non-defects: a diffuse direction can be near zero only with probability measure zero, and Metal
   draws a random vector even at fuzz zero, which is deterministic and contract-compliant.
   **CONFIRMED** (`src/material.rs:27,47`; `src/ray.rs:12-14`).

### Record and sphere seam (`src/hittable.rs`, `src/sphere.rs`)

1. The record is exactly `t`, `point`, ray-facing `normal`, branch-only `outward_normal` and
   `material: Rc<dyn Material>`, with no face flag, texture coordinates or `Copy`.
   **CONFIRMED** (`src/hittable.rs:11-17`; shared design `PLANS/shared/plan-a-A1+plan-b-B2.md:22`).
2. `HitRecord::new` turns the normal against the ray and stores the material; the list reads its
   running limit through `as_ref` without moving the record; every sphere record goes through the
   constructor; the material is shared with `Rc::clone`. **CONFIRMED**
   (`src/hittable.rs:21-40,62-69`; `src/sphere.rs:13,17,45-52`).
3. The stored outward normal has exactly one product consumer, the glass face-side test; that is
   what makes the branch-only field justified rather than speculative. **CONFIRMED**
   (`src/material.rs:71`; `src/hittable.rs:15,28-32,37`; `src/sphere.rs:45,50`).

### Render loop, sampling, scene and randomness (`src/main.rs`, `src/rng.rs`)

1. The 50-bounce loop, the sky gradient on a miss, absorption black, limit black and gamma 2 all
   match requirements 1 and 5. **CONFIRMED** (`src/main.rs:26,33-45,49-52,100-102`).
2. The jittered average, the 16 pass-through and the single seeded generator match requirements 5
   and 6; the scene holds the four contracted objects in order with the contracted materials.
   **CONFIRMED** (`src/main.rs:24,56-75,84-95,124`).
3. Module wiring is complete, every module has its header, and no dead-code allowance remains
   outside `Vec3::cross`. **CONFIRMED** (`src/main.rs:3-9`; `src/vec3.rs:22`).
4. Non-defects: the `to_byte` clamp is unreachable for current inputs but is a harmless standard
   guard; `Rng::new` maps seed zero to one to avoid the degenerate state; a zero sample count is
   documented as invalid and deliberately unvalidated; the two black returns have different
   semantics. **CONFIRMED** (`src/main.rs:42,45,80,101`; `src/rng.rs:9`).

### Tests, docs and drift

1. **Coverage gaps, not bloat.** Four requirement-level behaviors are not directly proven: the
   50-bounce black limit (`src/main.rs:33-45,132-146`), the metal fuzz blur, because both metal
   tests use fuzz zero while the scene uses 0.3 (`src/material.rs:156,179`; `src/main.rs:69`), the
   gamma-2 byte (`src/main.rs:100-102,132-146`), and nearest-hit selection, since no list test
   exists (`src/hittable.rs:60-70`). The sample average is proven only as a difference, not as the
   arithmetic mean (`src/main.rs:143-145`). **CONFIRMED.** They are consequences of the
   three-test-per-phase cap, not contract breaches; metal fuzz is the strongest follow-up
   candidate.
2. **Test budget holds:** 12 tests (3 main, 6 material, 2 sphere, 1 rng); the three phases added
   3, 3 and 2 tests, all within the §3a cap, and the one deleted test went with the behaviour it
   covered. No private-helper tests. The shared sphere setup duplicated between the two sphere
   tests is setup code, not a duplicate scenario. **CONFIRMED.**
3. Requirements 1 to 6 and the README are accurate for this branch; the repository map is
   discussed below. **CONFIRMED** (`docs/requirements.md:8-19`; `README.md:3,5-8`;
   `src/main.rs:104-126`).
4. No drift from the requirements or the frozen contracts: scene, materials, fuzz ownership, glass
   attenuation and the TIR draw order all match. **CONFIRMED** (`src/main.rs:54-77`;
   `phases/done/A1r-diffuse-and-metal-materials.md:21`; `phases/done/A2-glass.md:20`).
5. The only permanent file naming a plan is the deferred `Vec3::cross` comment. **CONFIRMED**
   (`src/vec3.rs:21`; `docs-pass.md:3-6`).

## Out-of-scope observations

- **Shared repository map drift.** `AGENT-INSTRUCTIONS/LOCAL/project.md:5` now names `aabb.rs`,
  `plane.rs`, `triangle.rs` and a command line that do not exist on this branch. They belong to
  plan-b (`git log --all`: `c5eb011`) and plan-c, and the file is the shared workspace map. It
  should be confirmed at integration, not edited from this plan. **CONFIRMED.**
- Requirements 7 to 13 (face side, texture coordinates, new shapes, boxes, PNG, command line,
  progress) describe other plans' work and are absent here by design.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:39` still carries the "Until the command-line phase lands"
  fallback sentence; it is recorded as this plan's release item in `docs-pass.md:7-12`.
- The `Vec3::cross` dead-code allowance and its plan-naming comment predate the branch and are
  deferred to the release (`docs-pass.md:3-6`).
- The branch-only `outward_normal` field is planned to disappear at the release in favour of the
  geometry plan's `front_face`; the A2 frozen contract records the adaptation.

## Complexity, duplication, dead code, test bloat, stale docs and drift

- **Complexity and dead code:** clean. Every branch is reachable; the only allowances are the
  deferred `Vec3::cross`; no fallback colour, second scatter path or defensive layer exists.
- **Duplication:** one benign duplicated scalar. `Dielectric::scatter` and the `refract` helper
  each compute the same cosine (`src/material.rs:78,95`). The helper is a self-contained pure
  function and the cost is one dot product; reported as a minor observation, not a defect, and no
  change is warranted.
- **Test bloat:** none; the budget holds and no test is a duplicate scenario or a private-helper
  test. The coverage gaps above are the opposite side of that budget.
- **Stale docs:** none on this branch. The shared map and the gates fallback are cross-plan
  integration items listed above.
- **Drift from the user's decisions:** none found.

## User-review list

1. **Accept the four coverage gaps as budget consequences** (bounce-limit black, metal fuzz blur,
   gamma-2 byte, nearest-hit selection), or ask for a remediation phase; the plan's requirements
   and gates are met either way. Metal fuzz is the strongest candidate if one is wanted.
2. **Accept the shared repository-map mismatch as other plans' work**, to be confirmed at
   integration rather than fixed on this branch.
3. **Accept the benign duplicated cosine** as not worth a code change.

## Render evidence

Commands run from this worktree at revision `1c005e7` (all exit 0):

```sh
~/.cargo/bin/cargo build --release            # Finished release profile
./target/release/toy-raytracer > /tmp/opencode/closing-survey.ppm
./target/release/toy-raytracer > /tmp/opencode/closing-survey-repeat.ppm
cmp /tmp/opencode/closing-survey.ppm /tmp/opencode/closing-survey-repeat.ppm   # silent
```

- Byte comparison: the two renders are identical (requirement 6).
- Header: `P3`, then `200 100`, then `255`; the file has 20003 lines (header plus 200 x 100
  pixels).
- Converted with a throwaway standard-library script at `/tmp/opencode/ppm2png.py` to
  `/tmp/opencode/closing-survey.png` (22598 bytes) and opened with the image reader.
- Picture: a gradient sky white at the horizon and light blue above; a grey ground filling the
  lower half; the matte red-brown centre sphere; the grey metal sphere on the right resting on the
  ground; the glass sphere on the left at the mirror position, showing the sky and ground refracted
  with a bright rim. Silhouettes are smooth; visible grain remains on the ground and sphere
  shading at 16 samples, as expected. No flat opaque glass fill, no normal-gradient colours and no
  unexplained black regions.

## User acceptance

2026-12-08. The user reviewed the findings and the rendered image and accepted both, including the
three user-review items as recorded: the four budget-caused coverage gaps, the shared
repository-map mismatch owned by the other plans, and the benign duplicated cosine.

