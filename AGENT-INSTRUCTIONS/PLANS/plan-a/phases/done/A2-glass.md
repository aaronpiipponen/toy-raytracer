## Phase A2 - Glass (done)

**Frozen contract**

- `src/material.rs` defines `Dielectric { pub refractive_index: f64 }` with
  `Dielectric::new(refractive_index)` for an index above 1, and implements `Material` for it.
- `Dielectric::scatter` derives `entering` as `ray_in.direction.dot(hit.normal) < 0.0` against the
  outward normal the record carries. It chooses `normal = hit.normal` when entering and
  `normal = -hit.normal` when leaving, so `normal` faces the ray in both cases and the refraction
  frame is the glass's frame.
- The refractive index ratio is `1.0 / refractive_index` when entering and `refractive_index` when
  leaving. The ray bends toward the surface normal on entry and away from it on exit.
- Total internal reflection short-circuits the random draw: when
  `eta_ratio * sin_theta > 1.0`, the scattered ray reflects. Otherwise `schlick(cos_theta,
  eta_ratio)` provides the reflectance, and the ray reflects when that reflectance exceeds one
  draw from the passed `Rng`, else it refracts. The draw is the only use of `Rng` in the material.
- `Dielectric::scatter` returns white attenuation `(1.0, 1.0, 1.0)` on every scatter and never
  returns `None`. Glass adds no albedo or tint.
- The helpers `refract(uv, n, eta_ratio)`, using `.abs()` before the parallel square root, and
  `schlick(cosine, eta_ratio)`, using `(1.0 - cosine).powi(5)`, sit beside `reflect`.
- `HitRecord`, `Sphere`, `Ray`, `Vec3`, the camera, the render loop, the sample logic, the command
  line and the output keep their A1/A3 shape on this branch. Glass adds no face flag, medium stack,
  epsilon guard or angle clamp.
- `scene()` in `src/main.rs` adds one glass sphere with `Dielectric::new(1.5)`, centre
  `(-1.1, 0.0, -1.0)` and radius `0.5`, after the metal sphere. It sits left of the centre sphere
  with a centre distance of 1.1 against a combined radius of 1.0, and its base meets the ground at
  `y = -0.5`.
- At the release merge, `entering` becomes `hit.front_face` and `normal` is always `hit.normal`,
  because the merged record's normal always faces the ray. The refraction math, the eta choice and
  the Schlick step do not change.

**Verified**

- Tests in `src/material.rs`: `glass_refracts_an_entering_ray_toward_the_normal`,
  `glass_reflects_a_leaving_ray_past_the_critical_angle` and
  `glass_reflects_a_grazing_entering_ray_by_schlick` are new. Three new test functions, none deleted
  or adapted.
- `cargo build`, `cargo test` (12 passed), `cargo clippy -- -D warnings`, `cargo fmt --check` and
  `git diff --check` pass.
- The rendered-image gate passes: two release renders are byte-identical, the glass sphere appears
  left of centre with an inverted backdrop, and the matte centre and metal spheres are intact.
- No `docs/` change is needed: requirement 4 already states glass refraction, total internal
  reflection, the Schlick choice and no attenuation.
