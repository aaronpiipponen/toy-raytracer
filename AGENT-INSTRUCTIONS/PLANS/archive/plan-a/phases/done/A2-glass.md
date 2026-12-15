## Phase A2 - Glass

**Status:** done.
**Frozen at:** `451df577eba48c45ddc4b0318f923d074298e77f`.

## Contract later phases depend on

- `Dielectric` in `src/material.rs` holds one refractive index, `ior`, and implements
  `Material::scatter` on the one constructor `new(ior)`.
- `scatter` reads entering from leaving `hit.front_face` (refraction ratio `1/ior` entering,
  `ior` leaving) and uses the ray-facing `hit.normal` as the frame normal. No outward normal is
  read.
- Reflection occurs on total internal reflection or by Schlick's approximation against
  `rng.next_f64()`. Otherwise the ray refracts by Snell's law.
- `scatter` always returns white attenuation with a scattered ray. Glass never absorbs.
- The scene in `src/main.rs` holds one glass sphere: centre `(-1.0, 0.0, -1.0)`, radius `0.5`,
  `Dielectric::new(1.5)`, beside the diffuse centre and ground spheres and the metal sphere.
- `front_face` in `src/hittable.rs` carries no `#[allow(dead_code)]` because `Dielectric` reads
  it. `u` and `v` keep theirs.

## Invariants preserved

- No dependency in `Cargo.toml`; standard library only.
- Rendering stays single-threaded with no `unsafe`, and all randomness comes from the seeded
  generator in `src/rng.rs`.
