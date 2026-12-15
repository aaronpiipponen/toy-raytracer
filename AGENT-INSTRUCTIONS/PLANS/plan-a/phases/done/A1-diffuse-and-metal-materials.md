## Phase A1 - Diffuse and metal materials

**Status:** done.
**Frozen at:** `674e544325f37614421e8ea5e701538541396730`.

## Contract later phases depend on

- Materials are a `Material` trait in `src/material.rs`. A scatter call given the incoming ray, the
  hit record and the render loop's one seeded generator returns an attenuation colour and a scattered
  ray starting at the hit point, or nothing when the ray is absorbed.
- Every hit record carries the hit object's material, shared as `Rc<dyn Material>`, so the render
  loop scatters through the trait without knowing the object. Every sphere carries the material its
  records return.
- A diffuse material attenuates by its albedo and scatters around the surface normal.
- A metal material reflects about the normal, blurred by its fuzz factor, attenuates by its albedo,
  and absorbs a reflection that points into the surface.
- The render loop follows scattered rays to a bounce limit of 50, returns black at the limit or on
  absorption, applies gamma 2 on output, and draws all randomness from the one generator in
  `src/rng.rs` seeded in `render`, so a render is reproducible.
- The scene's centre sphere and ground are diffuse, and a metal sphere rests on the ground.

## Invariants preserved

- No dependency in `Cargo.toml`; standard library only.
- Rendering stays single-threaded with no `unsafe`.
