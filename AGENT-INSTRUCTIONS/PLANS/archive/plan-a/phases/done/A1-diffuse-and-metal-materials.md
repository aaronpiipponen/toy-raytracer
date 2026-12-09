## Phase A1 - Diffuse and metal materials

**Status:** done.
**Gate level:** standard.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `src/material.rs` owns the `Material` trait. A material receives the incoming ray, the hit record and the one seeded generator, and returns the attenuation and the scattered ray, or nothing when the ray is absorbed. The attenuation multiplies the running colour, and the scattered ray starts at the hit point.
- The module provides `Lambertian` (an albedo) and `Metal` (an albedo and a fuzz factor in 0..=1), plus the private `reflect` helper, which later materials in the same module reuse.
- A metal reflection that points into the surface is absorbed.
- `HitRecord` carries `Rc<dyn Material>` for the object that was hit. The record is no longer `Copy`, so `HittableList::hit` reads the nearest distance without moving it.
- `Sphere` holds an `Rc<dyn Material>` and clones it onto every record it returns.
- `HitRecord.normal` is the outward normal of the sphere, computed as `(point - center) / radius`. No front-face flag exists. A material that must tell entering from leaving derives that from `ray_in.direction.dot(hit.normal)`.
- The render loop follows up to 50 scatterings, multiplying attenuation into the running colour. A miss returns the running colour times the sky gradient. An absorbed ray, or a ray still scattering after 50 bounces, returns black.
- Output applies gamma 2 by taking the square root of each clamped channel.
- One seeded generator is created per render and threaded through every scatter. The seed is fixed, so the same code renders identical bytes.
- The scene holds the matte centre sphere, the matte ground and one metal sphere on the right.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering.
- All randomness comes from the one seeded generator in `src/rng.rs`.
- Reproducibility: the same render options produce the same bytes.
