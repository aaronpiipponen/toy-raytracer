# Shared design: plan-a A2 + plan-c C3

Settled 2026-12-08. The target shape of the merged `src/main.rs` render seam. Each plan reaches it
on its own branch; the release resolves the textual conflict by this design. No commits move between
plan branches.

## Target merged `src/main.rs`

- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` (plan-c C1's signature).
- One `let mut rng = Rng::new(SEED);` created in `render` before the loops; `SEED: u64 = 7`
  (plan-a A1). One stream, consumed in row-major order by every sample of every pixel; no reseed per
  pixel or per sample.
- Per pixel: per sample, `ray_colour(&camera.ray(u, v), &world, &mut rng)`, summed and divided by
  `samples`. Jitter inside the pixel is plan-a's later samples phase; until then every sample of a
  pixel uses the same ray but still draws fresh values from the stream.
- `ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour`: plan-a A1's 50-bounce
  scattering loop (`MAX_BOUNCES = 50`) with the `sky_colour` helper.
- `to_byte(channel: f64) -> u8` is `pub(crate)` and applies gamma 2:
  `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`.
- `mod rng;` is bare: no `#[allow(dead_code)]`, no plan-referencing comment.
- Constants: plan-c's `DEFAULT_WIDTH`, `DEFAULT_HEIGHT`, `DEFAULT_SAMPLES`, `DEFAULT_OUTPUT`; plan-a's
  `SEED` and `MAX_BOUNCES`.
- Everything else is plan-c's: `Settings`, `parse_args`, `run`, `main`, `write_ppm`, `png::write_png`.
- The scene is plan-a's material scene from A1, plus whatever each plan adds to it later.

## Which plan changes what

- **plan-a.** A1 landed the material trait, the bounce loop, `sky_colour`, `SEED`/`MAX_BOUNCES`,
  the gamma-2 body and the bare `mod rng;`. Its samples phase (A3) adds the `samples` parameter and
  per-sample jitter on plan-a's branch, converging on the target above. A2 (glass) changes only
  `src/material.rs`, the `Dielectric` import and the glass sphere in `scene()`; it touches no seam
  above.
- **plan-c.** C1 landed `render(width, height, samples)`, settings, the CLI, PNG/PPM and
  `pub(crate) to_byte`. Its branch keeps `#[allow(dead_code)] mod rng;` because the generator is
  unused there. C3 adds the progress line in the outer row loop and the `to_byte` doc comment for
  the code that exists on that branch.

## What each may rely on

- plan-a may rely on plan-c's `render(width, height, samples)` signature, `pub(crate) to_byte` and the
  `DEFAULT_*` constants as the shape its samples phase converges to. It must not add a second render
  path or a second generator.
- plan-c may rely on plan-a's `ray_colour(ray, world, rng)` signature and the single
  `Rng::new(SEED)` per render. C3 implements unchanged and reads neither `rng` nor `to_byte`.

## Release resolution (not branch work)

Two facts exist on one branch only, so the release merge resolves them:

- `to_byte`'s doc comment must state gamma 2. plan-c's C3 writes the clamping-only wording for the
  code on its branch.
- `the_center_pixel_shows_the_sphere_facing_the_camera` is deleted. plan-c keeps it on its branch for
  its own gates; plan-a already deleted it.

## Out of scope of this pair

The hit-record shape (`front_face`, the ray-facing `normal`, `u`, `v`, and the material) is owned by a
separate plan-a + plan-b overlap. plan-a's A2 (glass) is not detailed until that is settled. Nothing
here settles it.
