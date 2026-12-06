## Phase A2 - Glass [DONE]

Frozen contracts later phases depend on:

- `src/material.rs` owns `Dielectric { pub refractive_index: f64 }` with `Dielectric::new`. It is one
  more `impl Material`; the `Material` trait (`scatter` returns the attenuation and the scattered
  ray, or nothing when the ray is absorbed) is unchanged.
- `Dielectric::scatter` reads the outward `HitRecord.normal` and the ray direction: a ray travelling
  against the outward normal is entering, and the normal it uses faces against the ray. The index
  ratio is air to glass when entering and glass to air when leaving. It reflects when
  `eta_ratio * sin_theta > 1.0`, otherwise it reflects when `schlick(cos_theta, eta_ratio)` exceeds
  one `rng.next_f64()` and refracts otherwise. Total internal reflection draws no random value and
  the Schlick branch draws exactly one. The attenuation is `Colour::new(1.0, 1.0, 1.0)`.
- Private helpers `refract(direction, normal, eta_ratio)` and `schlick(cosine, eta_ratio)` sit beside
  the private `reflect` helper in `src/material.rs`.
- `src/main.rs` imports `Dielectric` and the fixed scene holds four spheres: the red `Lambertian`
  sphere, the ground, the `Metal` sphere, and a `Dielectric::new(1.5)` glass sphere at
  `Vec3::new(-0.9, -0.2, -1.0)` with radius 0.3.
- Two tests in `src/material.rs` cover total internal reflection and entering refraction at a fixed
  seed; they reuse the `hit_with` helper.
- `HitRecord`, `Sphere`, the render loop, `to_byte`, `docs/requirements.md` and `README.md` are
  unchanged.
- Release carry-over: `Dielectric` reads the outward normal. When the geometry plan's face-side
  change lands (normal facing against the ray plus `front_face`, settled in `full-plan.md` binding
  design rules), the release adapts `Dielectric` to read `front_face`. The glass logic itself is
  unchanged.
