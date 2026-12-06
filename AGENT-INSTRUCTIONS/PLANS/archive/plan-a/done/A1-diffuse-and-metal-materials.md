## Phase A1 - Diffuse and metal materials [DONE]

Implemented and verified. Build instructions retired. Later phases consume these
frozen contracts:

- `src/material.rs` owns the `Material` trait (`scatter` returns the attenuation and the scattered
  ray, or nothing when the ray is absorbed), `Lambertian`, `Metal`, and the private `reflect` and
  `random_unit_vector` helpers. A later material is one more `impl Material`; the trait shape is not
  changed.
- `HitRecord` in `src/hittable.rs` carries the hit object's `Rc<dyn Material>`. It is not `Copy`,
  and its `normal` is the outward normal written by the shape. `HittableList::hit` keeps its limit
  without moving the record.
- `Sphere::new` takes the material and stores it; every hit clones it onto the record.
- `src/main.rs` owns the fixed `SEED`, the 50-bounce limit, the bounce loop in `ray_colour`, the
  single `Rng` created in `render`, gamma 2 in `to_byte`, and the three-sphere scene (two
  `Lambertian`, one `Metal`). A ray still bouncing at the limit is black.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` repository map names `material.rs`.
- Known carry-over: the `HitRecord` face-side and normal shape shared with plan-b B1 is unsettled,
  so the ray-facing-normal decision A2 depends on is still open. Plan-b B1's written spec also
  assumes `HitRecord: Copy` and a struct-literal construction that A1 replaced.
