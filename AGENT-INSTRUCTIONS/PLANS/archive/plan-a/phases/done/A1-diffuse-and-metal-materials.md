## Phase A1 - Diffuse and metal materials

**Status:** done.
**Depends on:** none (starting tree at `e180476`).

**Frozen contract:**
- `src/material.rs` holds the `Material` trait, `Lambertian`, `Metal` and the private `reflect` and
  `random_unit_vector` helpers. A material returns `Some((attenuation, scattered ray))`, with the
  scattered ray starting at the hit point, or `None` when the ray is absorbed. The render loop reads
  only the trait and has no per-material branch.
- `Lambertian` scatters along the unnormalised sum of the hit normal and a random unit vector, and
  always returns its albedo.
- `Metal` reflects the incoming unit direction about the hit normal, adds a random unit vector
  scaled by its fuzz factor, and absorbs a reflected direction that points into the surface. It
  returns its albedo otherwise.
- `HitRecord` carries the hit object's `Rc<dyn Material>`; it is not `Copy`, and `HittableList::hit`
  reads the nearest distance through a reference.
- `Sphere` owns its material and clones the `Rc` onto each record. `HitRecord.normal` is the shape's
  outward normal.
- The renderer creates one `Rng` seeded with `SEED` per render and threads it through every scatter,
  so the same options give the same bytes.
- A ray scatters up to 50 times. Absorption or reaching the limit returns black; a miss returns the
  accumulated attenuation times the sky gradient.
- `to_byte` applies gamma 2 by square root after clamping.
- The scene has a matte red-brown centre sphere, a matte grey ground and a grey metal sphere with
  fuzz `0.3` on the right. Material and scene values are literals in `scene()`.
- At one sample per pixel the image carries diffuse noise and occasional black pixels where a path
  reaches the bounce limit. Sample averaging smooths them.
- The existing tests cover scattering direction, albedo, metal absorption and the sky row. No render
  test pins a surface colour.
- `docs/requirements.md` and `README.md` needed no wording change. The repository map in
  `AGENT-INSTRUCTIONS/LOCAL/project.md` names `src/material.rs`.
- No dependency, no `unsafe`, single-threaded rendering, and all randomness from `src/rng.rs`.
