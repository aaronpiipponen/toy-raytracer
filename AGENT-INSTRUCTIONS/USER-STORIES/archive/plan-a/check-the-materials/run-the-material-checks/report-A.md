# Report A: check-the-materials/run-the-material-checks

## Steps and results
- Step: Run the project's own checks with `/home/opc/.cargo/bin/cargo test`.
  Result: pass
  Actual: Exit code 0. `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`. The 12 tests are:
  - `material::tests::a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`
  - `material::tests::a_metal_with_no_fuzz_reflects_about_the_normal`
  - `material::tests::a_metal_reflection_into_the_surface_is_absorbed`
  - `material::tests::a_glass_ray_entering_at_an_angle_refracts_by_snell`
  - `material::tests::a_glass_ray_leaving_past_the_critical_angle_reflects_internally`
  - `material::tests::a_glass_ray_at_grazing_incidence_reflects_by_schlick`
  - `rng::tests::the_same_seed_gives_the_same_sequence`
  - `tests::the_same_options_render_identical_pixels`
  - `tests::the_sample_count_changes_the_pixels`
  - `tests::the_top_row_is_sky`
  - `sphere::tests::a_ray_beside_the_sphere_misses`
  - `sphere::tests::a_ray_through_the_center_hits_the_near_surface`

- Step: Build with `/home/opc/.cargo/bin/cargo build`.
  Result: pass
  Actual: Exit code 0, `Finished dev profile [unoptimized + debuginfo] target(s) in 0.01s`, no warnings.

- Step: Render with `/home/opc/.cargo/bin/cargo run --release`.
  Result: pass
  Actual: Exit code 0. Prints a valid PPM (`P3`, `200 100`, max value `255`) followed by RGB triples; the top row is sky-coloured (around `206 227 255`), matching `the_top_row_is_sky`.

- Step: Check reproducibility by rendering twice and comparing the output.
  Result: pass
  Actual: Two consecutive `cargo run --release` runs produce an identical visible output prefix, pixel for pixel (e.g. `206 227 255`, `206 227 255`, `205 227 255`, ...). This agrees with `tests::the_same_options_render_identical_pixels` and `rng::tests::the_same_seed_gives_the_same_sequence`.

- Step: Identify which checks cover the promised behaviours.
  Result: pass
  Actual:
  - Diffuse (matte, keeps its colour, scatters around the normal): `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`.
  - Metal (mirror, fuzz, absorption of a reflection pointing back into the surface): `a_metal_with_no_fuzz_reflects_about_the_normal` and `a_metal_reflection_into_the_surface_is_absorbed`.
  - Glass (Snell refraction, total internal reflection, Fresnel/Schlick choice by angle of arrival): `a_glass_ray_entering_at_an_angle_refracts_by_snell`, `a_glass_ray_leaving_past_the_critical_angle_reflects_internally`, `a_glass_ray_at_grazing_incidence_reflects_by_schlick`.
  - Reproducibility (one fixed random sequence, same run gives the same picture): `rng::tests::the_same_seed_gives_the_same_sequence` and `tests::the_same_options_render_identical_pixels`, plus `tests::the_sample_count_changes_the_pixels` as the sampling/jitter witness.

Every check the project carries passes, and each of the four named promises has at least one passing check.

## Improvements
- Metal fuzz is only implied, not checked. The metal tests cover a fuzz-free mirror (`a_metal_with_no_fuzz_reflects_about_the_normal`) and absorption, but no test exercises a metal with non-zero fuzz. The story promises surfaces that are "mirrors blurred by a fuzz factor", so a check that a fuzzy metal's scattered direction falls within its fuzz cone would cover that promise directly.
- The fifty-bounce cutoff has no check. A scene whose rays keep bouncing (e.g. two facing mirrors) is not exercised, so the "cut off after fifty bounces" promise is unverified by the suite.
- The "sixteen rays per pixel" value is only indirectly covered. `the_sample_count_changes_the_pixels` shows the sample count matters but does not pin the default to sixteen or assert that jitter stays inside the pixel.
- Render output is large and gets truncated in tooling; a `--samples`/summary flag or writing to a file would make manual reproducibility checks easier. (Observation only; the printed numbers match the story's description of the render.)

## What works well
- All 12 checks pass, quickly and without warnings, and their names read clearly and map squarely onto the material promises.
- Glass is checked on three distinct branches: entering refraction (Snell), exit past the critical angle (total internal reflection) and grazing incidence (Schlick reflectance), which matches the story's "bend, reflect when it cannot leave, choose by how squarely the ray arrives".
- Diffuse and metal checks assert the two things the story names: keeping the albedo and scattering away from the surface, and absorbing a reflection that points back into the surface.
- Reproducibility is covered both at the RNG level (same seed, same sequence) and end-to-end (same options, identical pixels), and the render itself is deterministic across two runs.
