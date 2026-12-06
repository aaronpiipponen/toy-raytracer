## Phase A1 - Diffuse and metal materials

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `146f97a` on branch `plan-a` (base `e180476`).

**Frozen contract:**
- `src/material.rs` holds the `Material` trait: `scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`. `Some((attenuation, scattered_ray))` is multiplied into the running colour; `None` absorbs the ray. `Lambertian::new(albedo)` scatters `hit.normal + a random unit vector` and attenuates by its albedo. `Metal::new(albedo, fuzz)` reflects the incoming unit direction about `hit.normal`, blurs it by `fuzz` times a random unit vector, and is absorbed when the reflection points into the surface.
- All randomness is one `Rng` created in `render` with `SEED = 7` and threaded through `ray_colour` and every material. No other random source exists.
- `HitRecord` in `src/hittable.rs` carries `Rc<dyn Material>` and no longer derives `Copy`; `HittableList::hit` reads the nearest `t` through `as_ref()`. `Sphere` holds `Rc<dyn Material>`, and `Sphere::new(center, radius, material)` puts a clone of it on every record.
- `src/main.rs` follows scattered rays for `MAX_BOUNCES = 50`, returning black at the limit and on absorption; a miss returns the running colour times the sky gradient from `sky_colour`. `to_byte` applies gamma 2 with `sqrt`.
- The fixed scene holds a diffuse centre sphere, a diffuse ground sphere and one metal sphere. Albedo and fuzz values are scene literals with no validation or clamping.
- Test budget: 3 test functions added in `src/material.rs`, 1 deleted from `src/main.rs`, 2 adapted in `src/sphere.rs`.

**Carry-over for A2:** the face-side shape A2 shares with the geometry plan is settled through the coordinator before A2 is detailed; A2 must work under the settled shape.
