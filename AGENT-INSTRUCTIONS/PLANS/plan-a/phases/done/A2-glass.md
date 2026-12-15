## Phase A2 - Glass (done)

**Status:** done. Frozen contract only; current source owns signatures and values.

- `Dielectric` in `src/material.rs` holds a refractive index and scatters through the one
  `Material` path: white attenuation on every path, never absorbed.
- Entering or leaving is decided inside `scatter` from the outward normal on the hit record and
  the ray direction. `HitRecord.normal` stays outward and gains no face flag.
- Total internal reflection and the Schlick approximation select reflection; Snell refraction
  selects the refracted direction. The Schlick choice draws from the render's seeded generator.
- The scene's glass sphere rests on the ground at the left and does not overlap the centre
  sphere.
- The repository map names glass among the materials in `material.rs`.
