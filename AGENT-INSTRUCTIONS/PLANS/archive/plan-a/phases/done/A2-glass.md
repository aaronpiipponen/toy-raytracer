## Phase A2 - Glass

**Status:** done.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`).

**Frozen contract:**
- `src/material.rs` holds `Dielectric { pub refractive_index: f64 }` with `Dielectric::new`, and it
  implements the existing `Material` trait. Its `scatter` always returns
  `Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))`, so glass does not attenuate.
- The entering test is the sign of `ray_in.direction.dot(hit.normal)` against the record's outward
  normal. A leaving ray flips a local copy of the normal. `HitRecord` keeps its outward `normal` and
  gains no face flag.
- The refraction ratio is `1.0 / refractive_index` when entering and `refractive_index` when leaving.
  Total internal reflection is `refraction_ratio * sin_theta > 1.0` and reflects the unit direction
  about the local normal. Otherwise Schlick's approximation, evaluated only when total internal
  reflection does not decide, reflects when its reflectance exceeds one `rng.next_f64()` draw and
  refracts when it does not.
- The private helpers `refract` and `reflectance` sit beside the existing `reflect`, which glass
  reuses. Schlick's reflectance is `r0 + (1 - r0) * (1 - cosine).powi(5)` with
  `r0 = ((1 - ratio) / (1 + ratio)).powi(2)`.
- The only randomness is that Schlick draw from the one `Rng` the render creates with `SEED`. There is
  no second generator and no new scene state.
- `scene()` adds one glass `Sphere` at `(-0.85, -0.25, -1.3)` with radius `0.25` and
  `Dielectric::new(1.5)`, after the metal entry. It rests on the ground at `y = -0.5` and does not
  intersect the centre sphere. The three existing entries keep their values and order.
- `src/main.rs` imports `Dielectric` in its existing material import. `HitRecord`, `Sphere`,
  `HittableList`, `ray_colour`, `render`, `to_byte` and `write_ppm` are unchanged.
- Three tests in `src/material.rs` cover total internal reflection from inside, refraction while
  entering, and Schlick reflection at a grazing angle. `assert_close` compares directions within
  `1e-9` and is a helper, not a test.
- Glass is a scene literal: the refractive index is not validated or clamped, and a zero-length
  ray direction is not guarded.
- Two renders with the same options are byte-identical. The repository map in
  `AGENT-INSTRUCTIONS/LOCAL/project.md` names the diffuse, metal and glass materials.
- `docs/requirements.md` item 4 already described the behaviour and needed no change. No dependency,
  no `unsafe`, single-threaded rendering, and all randomness from `src/rng.rs`.

**Carry-over (release):** the geometry plan turns `HitRecord.normal` into a ray-facing normal and
adds `front_face`. An outside hit keeps the same result, and the release changes this phase's
entering test to `front_face` and uses the record's already ray-facing normal directly, dropping the
local leaving flip that would otherwise point with the ray.
