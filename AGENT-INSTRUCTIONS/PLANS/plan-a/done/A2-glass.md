## Phase A2 - Glass

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `01abb3348d1e7e144247859479ce95dbe02d4c16` on branch `plan-a` (base `58c23a4`).

**Frozen contract:**
- `src/material.rs` holds `Dielectric { pub refractive_index: f64 }` with `pub fn new(refractive_index: f64) -> Self` and an `impl Material` beside `Lambertian` and `Metal`. The `Material` trait is unchanged.
- `Dielectric::scatter` chooses `1.0 / refractive_index` when `hit.front_face` is true (entering) and `refractive_index` when it is false (leaving). It uses the ray-facing `hit.normal` for its cosine and adds no second face flag.
- It selects total internal reflection when `ratio * sin_theta > 1.0`; otherwise Schlick's approximation supplies the reflection probability and it consumes exactly one `rng.next_f64()` per scatter. Reflection reuses the existing private `reflect`, and refraction and the Schlick term live in the private helpers `refract(unit_direction, normal, ratio)` and `schlick(cosine, refractive_index)`.
- It returns white attenuation `Colour::new(1.0, 1.0, 1.0)` and the scattered ray from `hit.point`; glass does not absorb or tint. No refractive-index clamp or degenerate-ray guard exists.
- `src/main.rs` imports `Dielectric` and `scene()` adds one glass sphere at `(-0.85, -0.25, -1.3)` with radius `0.25` and refractive index `1.5`, beside the two diffuse spheres and the metal sphere. Nothing else in the scene, the bounce loop, gamma or the output changed.
- Test budget: 2 test functions added in `src/material.rs`, 0 deleted.
- `docs/requirements.md` item 4 already states this behaviour; no documentation page changed.
