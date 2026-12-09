## Phase A1r - Diffuse and metal materials under the shared hit-record design

**Status:** done.
**Frozen contract for later phases and the release.** Current source owns the exact signatures, scene values and line numbers.

### Material seam
- `src/material.rs` holds the `Material` trait and the materials. `scatter` takes the incoming ray, the hit record and the seeded generator, and returns the attenuation colour with the scattered ray, or nothing when the surface absorbs the ray. The scattered ray starts at the hit point.
- `Lambertian` scatters in a random direction around the ray-facing normal, attenuated by its albedo, and always returns a scattered ray.
- `Metal` reflects the unit incoming direction about the ray-facing normal, adds fuzz times a random unit vector, and absorbs when the result points into the surface. Fuzz is not clamped.
- The private `reflect` helper and the private random-unit-vector helper live in this module. Every random value comes from `src/rng.rs`; no other random source exists.

### Hit record and shapes
- `HitRecord` carries `Rc<dyn Material>` and a normal that always faces against the incoming ray. It is not `Copy`, and `HittableList::hit` reads the running limit through `as_ref`.
- The branch constructor is `HitRecord::new(ray, t, point, outward_normal, material)`. It turns the normal against the ray and stores the material. The record holds no face flag and no texture coordinates.
- `Sphere` owns `Rc<dyn Material>` and builds every record through that constructor. The material is the third argument of `Sphere::new`.
- The material tests are the only place that builds a `HitRecord` literal. They need it to reach the absorbed metal reflection, which the ray-facing constructor cannot produce.

### Render loop, output and scene
- `ray_colour(ray, world, rng)` follows scattered rays for at most 50 bounces. A miss returns the running colour times the one sky gradient. An absorbed ray or a ray still bouncing at the limit returns black. Gamma 2 is applied once when a channel becomes a byte.
- `render` owns the single generator, seeded with 7, and passes it to every pixel. The same options produce the same bytes.
- `scene()` gives the centre sphere a diffuse material with albedo (0.7, 0.3, 0.3), the ground a diffuse material with albedo (0.8, 0.8, 0.8), and adds the metal sphere at (0.85, -0.25, -1.3) with radius 0.25, albedo (0.8, 0.8, 0.8) and fuzz 0.3.
- The repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names `material.rs`.

### Release and later-phase consequences
- The release takes the union record from `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A1+plan-b-B2.md`: the material field, `front_face`, `u` and `v`, one seven-argument constructor, and the borrowing limit read. The material test literals gain the face and texture fields.
- This branch has no face side. A2 derives entering from leaving on this branch from an outward normal and the ray direction, and at the release from the record's `front_face` with the ray-facing normal. A2 owns that adaptation.
