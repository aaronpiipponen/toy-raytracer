## Phase A1 - Diffuse and metal materials (done)

**Frozen contract**

- `src/material.rs` defines the `Material` trait:
  `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`.
  `Some((attenuation, scattered))` multiplies the running colour by the attenuation and continues
  from the scattered ray. `None` absorbs the ray, and that contribution is black.
- `Lambertian { albedo }` scatters in `hit.normal + random_unit_vector(rng)` and does not normalize
  or guard near-zero directions. `Metal { albedo, fuzz }` reflects `ray_in.direction.unit()` about
  `hit.normal`, adds `random_unit_vector(rng) * fuzz`, and is absorbed when the result dots
  `hit.normal` at or below zero. `random_unit_vector` rejects points outside the unit ball drawn
  from the one `Rng` and normalizes the accepted point.
- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal` and `material: Rc<dyn Material>`,
  is no longer `Copy`, and `HittableList::hit` reads the running limit through `nearest.as_ref()`.
- `Sphere` holds `material: Rc<dyn Material>` with `Sphere::new(center, radius, material)` and
  clones it onto every record it returns.
- `ray_colour(ray, world, rng)` follows at most `MAX_BOUNCES = 50` scatterings from a running colour
  of 1. A miss returns the running colour times the sky gradient, which `sky_colour` expresses once.
  An absorbed ray and a ray still alive after the limit return black.
- `render` owns one `Rng::new(SEED)` with `SEED = 7` and passes it down. No other random source
  exists. `to_byte` applies gamma 2 with `sqrt` after clamping.
- `scene()` holds a matte red-brown centre sphere, a matte grey ground sphere and a grey metal
  sphere of radius 0.25 at (0.85, -0.25, -1.3) with fuzz 0.3, added in that order.
- Later phases extend these seams: materials dispatch only through `Material`, and the render loop
  knows only `material.scatter`.

**Verified**

- Tests: `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`,
  `a_metal_with_no_fuzz_reflects_about_the_normal` and
  `a_metal_reflection_into_the_surface_is_absorbed` are new; the normal-colour pixel test is deleted;
  both `Sphere` tests pass a material; `the_top_row_is_sky` and the RNG test are unchanged. Three new
  test functions, one deleted.
- `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` and `git diff
  --check` pass. Two release renders are byte-identical. The PNG shows the matte spheres and the
  metal sphere; its 14 pure-black pixels of 20000 are absorbed metal reflections and the bounce
  limit at one sample per pixel.
