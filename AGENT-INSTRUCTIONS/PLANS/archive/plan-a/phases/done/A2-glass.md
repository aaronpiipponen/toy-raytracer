## Phase A2 - Glass

**Status:** done.
**Gate level:** standard.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `src/material.rs` provides `Dielectric`, constructed with a refractive index, returning a white attenuation and a scattered ray started at the hit point. It never absorbs.
- Glass derives entering from leaving from the ray direction alone: it treats `ray_in.direction.dot(hit.normal) < 0.0` as entering and flips its own local copy of the outward normal. `HitRecord` still has no front-face flag; the normal stays the outward normal.
- Its direction is total internal reflection when refraction cannot occur, reflection by Schlick's approximation when the seed's next value is below the Schlick term, and refraction otherwise. Every random choice comes from the one seeded generator threaded through the render.
- The module also provides the private `refract` and `schlick` helpers beside `reflect`; later materials reuse these instead of duplicating them.
- The scene holds one glass sphere on the left, beside the matte centre sphere, the ground and the metal sphere on the right. Nothing else in the scene, render loop or output changed.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering.
- All randomness comes from the one seeded generator in `src/rng.rs`; the same render options produce the same bytes.
- The repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names the glass material.
