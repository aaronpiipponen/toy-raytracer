# Survey area: hit record, shapes and render pipeline (2026-12-09)

Read-only ops-scout return for the plan-a closing survey, range `e180476..c55141a`.

## Answer

All the checkpoints in this area match requirements items 1, 2, 5 and 6 and the A1/A2/A3 frozen
contracts; no defect, drift or minor issue (severity: none). `HitRecord` carries `Rc<dyn Material>`,
has no `derive`, is not `Copy`, and `HittableList::hit` borrows through `nearest.as_ref().map_or`;
`Sphere` owns its material and clones the `Rc` onto each record. The render loop runs 50 scatter
iterations, returns black on absorption or when the limit is exhausted, and returns accumulated
attenuation times the sky on a miss; `to_byte` applies gamma 2 (sqrt after clamp). The 4-object scene
and its positions match the contracts exactly (glass and metal both rest on the ground at y=-0.5;
glass is 0.935 from the centre sphere, >0.75 sum of radii). Sampling is one per-render `Rng::new(SEED)`
with a u-then-v jitter per sample, no second source, no re-seeding, no single-sample branch, and two
renders are byte-identical. `cargo test` passes 12/12.

## Evidence

- `src/hittable.rs:11-16` - `HitRecord` fields include `material: Rc<dyn Material>`; no `#[derive]`
  present (grep confirms only `Vec3`, `Ray`, `HittableList` derive).
- `src/hittable.rs:39` - `let limit = nearest.as_ref().map_or(t_max, |hit| hit.t);`.
- `src/sphere.rs:13,17,49` - `Sphere { material: Rc<dyn Material> }`, set in `new`, `Rc::clone`d onto
  the record.
- `src/main.rs:25,33-46` - `MAX_BOUNCES = 50`; loop `0..MAX_BOUNCES`; `None` scatter -> black line 40;
  loop exhausted -> black line 45; miss -> `colour * sky_colour(&ray)` line 42.
- `src/main.rs:98-100` - `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`.
- `src/main.rs:55-74` - four spheres: (0,0,-1) r0.5 red-brown Lambertian; (0,-100.5,-1) r100 grey
  Lambertian; (0.85,-0.25,-1.3) r0.25 Metal fuzz 0.3; (-0.85,-0.25,-1.3) r0.25 Dielectric 1.5.
- Numeric check - glass-centre distance 0.9354 vs sum radii 0.75; glass/metal bottom y=-0.5 = ground
  top y=-0.5.
- `src/main.rs:79-96` - `render(width,height,samples)`, `Rng::new(SEED)` at line 82, per sample `u`
  then `v` jitter lines 88-89, sum/samples line 92; no `samples == 1` branch.
- `src/main.rs:48-51` - single `sky_colour`; grep shows no duplicate sky expression.
- grep for `thread_rng|rand::|SystemTime|getrandom|...` -> no matches; only `Rng::new(SEED)` and
  per-material test RNGs.
- `src/main.rs:84-89` + `src/camera.rs:31-35` - u,v in 0..1 lower-left; rows `(0..height).rev()` map
  top -> v about 1, so no vertical flip or off-by-one; jitter stays within `[col/width,(col+1)/width)`.
- `cargo test` -> `test result: ok. 12 passed; 0 failed`.
- two renders -> identical sha256 and `cmp` IDENTICAL.

## Unknowns / out-of-scope observations

- Requirements items 7-13 (face-side/front_face, texture coords, planes/triangles, AABBs, PNG, CLI,
  progress on stderr) are not implemented at `c55141a`; `main.rs` still writes PPM to stdout. Expected,
  not drift: `full-plan.md:6-7` assigns geometry and output to other plans, and `main.rs:1` describes
  the current PPM output.
- Interpretation only: `Metal` absorbs when the post-fuzz `scattered.dot(normal) <= 0.0`
  (`material.rs:53`); matches the standard reading of "a reflection that points into the surface" and
  the A1 contract, so not a finding.
