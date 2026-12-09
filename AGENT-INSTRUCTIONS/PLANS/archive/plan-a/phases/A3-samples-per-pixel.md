## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 (frozen contract: the bounce loop in `ray_colour`, the one seeded generator per render, gamma 2 output, the scene) and A2 (frozen contract: the glass sphere in the scene, the material trait). Base revision for this phase: `8c500f3`.
**Scope:** `render` takes a sample count; every pixel averages that many rays, each jittered inside the pixel with `Rng::next_f64`, from the one generator created per render. `main` passes a default of 16. Nothing else changes: no command-line option, no scene, material, camera, output-format or gamma change.
**Gate level:** standard - bounded runtime behaviour in the render loop, no durable state, config, security or data-access seam; targeted tests plus the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** this phase adds exactly one render parameter and the per-pixel averaging loop around the existing `ray_colour` call. It does not add a command-line option (the output plan owns `--samples`), a zero-sample guard, adaptive or stratified sampling, a per-pixel generator, jittered pixel filters, motion blur, concurrency or any new dependency. A sample count of zero is not handled: no caller passes one before the command-line phase validates `--samples`.

**Current state (verified):**
- `src/main.rs:22-25` - `const WIDTH: usize = 200; const HEIGHT: usize = 100; const SEED: u64 = 7; const MAX_BOUNCES: usize = 50;`.
- `src/main.rs:27-46` - `fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour` follows scatterings and returns the attenuated sky colour or black; it owns no randomness of its own beyond the `rng` handed to it.
- `src/main.rs:53-76` - `fn scene() -> HittableList` holds the matte centre sphere, the matte ground, the metal sphere and the glass sphere.
- `src/main.rs:78-92` - `/// Every pixel's colour, row by row from the top.` `fn render(width: usize, height: usize) -> Vec<Colour>` creates `Rng::new(SEED)`, loops `for row in (0..height).rev()` and `for column in 0..width`, computes `u = column as f64 / (width - 1) as f64` and `v = row as f64 / (height - 1) as f64`, and pushes one `ray_colour(&camera.ray(u, v), &world, &mut rng)` per pixel.
- `src/main.rs:94-96` - `fn to_byte(channel: f64) -> u8` applies gamma 2 by square root of the clamped channel.
- `src/main.rs:98-115` - `fn write_ppm(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`.
- `src/main.rs:117-120` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and writes the PPM to standard output.
- `src/main.rs:122-131` - the tests module with the only `render` caller: `#[test] fn the_top_row_is_sky()` calls `render(WIDTH, HEIGHT)` and asserts `pixels[0].z > pixels[0].x`.
- `src/camera.rs:30-36` - `pub fn ray(&self, u: f64, v: f64) -> Ray` builds the ray through a viewport point, both `u` and `v` in 0..=1 from the lower left.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)`, `next_u64(&mut self) -> u64`, `next_f64(&mut self) -> f64` returning a value in 0..1.
- `src/vec3.rs:5` - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct Vec3`; `src/vec3.rs:40-45` - `impl Add for Vec3`; `src/vec3.rs:75-80` - `impl Div<f64> for Vec3` multiplying by `1.0 / divisor`; `Colour` is `Vec3`.
- `docs/requirements.md:17-18` - item 5 already states each pixel averages a configurable number of samples, default 16, jittered inside the pixel, with gamma 2 on output.
- Only `main` and the tests call `render`; no other caller exists (grep `render(` in `src/`).

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - hard invariants: no dependency, reproducible randomness from `src/rng.rs` under a fixed seed, single-threaded, no `unsafe`; rendering tests check a few pixels of a small image.
- `docs/requirements.md` item 5 - the sampling and gamma behaviour this phase implements, and item 6 for the seeded generator.
- `src/main.rs`, `src/camera.rs`, `src/rng.rs`, `src/vec3.rs` - the exact signatures above; use them and add nothing else.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate, the rendered-image conditional gate and its command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the changed doc comment and test names.

**Build plan:**
1. `src/main.rs:22-25` - add one constant after `HEIGHT` and before `SEED`:
   ```rust
   const SAMPLES: usize = 16;
   ```
2. `src/main.rs:78-92` - change the signature to `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` and replace the two per-pixel coordinate lines and the single push with per-pixel averaging. The whole function body becomes exactly:
   ```rust
   let world = scene();
   let camera = Camera::new(width as f64 / height as f64);
   let mut rng = Rng::new(SEED);
   let mut pixels = Vec::with_capacity(width * height);
   for row in (0..height).rev() {
       for column in 0..width {
           let mut colour = Vec3::new(0.0, 0.0, 0.0);
           for _ in 0..samples {
               let u = (column as f64 + rng.next_f64()) / width as f64;
               let v = (row as f64 + rng.next_f64()) / height as f64;
               colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
           }
           pixels.push(colour / samples as f64);
       }
   }
   pixels
   ```
   Keep the function's doc comment, extended to: `/// Every pixel's colour, row by row from the top, averaging `samples` jittered rays per pixel.` The jitter offsets `u` and `v` stay inside the pixel cell `[column, column + 1) / width` and `[row, row + 1) / height`. The one `Rng` is created before the loops and used for every jitter value, so sample count and jitter share the seeded stream.
3. `src/main.rs:117-120` - `main` calls `render(WIDTH, HEIGHT, SAMPLES)`; the PPM write is unchanged.
4. `src/main.rs:122-131` - tests: see the Tests section; adapt the existing test and add one.
5. Documentation: no `docs/` page is created, updated or deleted. `docs/requirements.md` item 5 already states this behaviour, `README.md` does not describe sampling, and the repository map line for `main.rs` already names the render loop, so none is stale. No `AGENT-INSTRUCTIONS/LOCAL/project.md` edit is needed.

**Callers / wiring to update:**
- `src/main.rs:118` `main` - passes `SAMPLES` to the new third parameter.
- `src/main.rs:128` `tests::the_top_row_is_sky` - passes a sample count as below.
- No other caller of `render`, `SAMPLES`, `WIDTH` or `HEIGHT` exists; `ray_colour`, `scene`, `Camera::ray`, `to_byte` and `write_ppm` keep their signatures.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The default lives in the `SAMPLES` constant; the output plan's command line later passes the parsed `--samples` value to `render`.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: adds `SAMPLES`, gives `render` a sample count, averages jittered samples per pixel, and updates its two callers.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only.
- All randomness stays in the one `Rng::new(SEED)` created inside `render`, drawn through `next_f64`; never re-seed per pixel or per sample, never create a second generator, never call an OS or time source.
- Single-threaded, no `unsafe`.
- Do not add argument parsing, a `--samples` flag or any other command-line change; the output plan owns those.
- Do not guard, clamp or special-case `samples == 0`, and do not add a fallback sample count.
- Do not change `ray_colour`, `scene`, `Camera`, `to_byte`, `write_ppm`, the PPM format, the bounce limit, gamma, the materials or the scene objects.
- Do not add adaptive sampling, stratified or filtered jitter, a per-sample weighting, a second averaging path or a new module.
- Keep the pixel loop row-major from the top row down and one generator shared across all pixels and samples.
- Permanent code comments and docs never mention a plan or phase.

**Tests:**
- Changed: `src/main.rs` - `the_top_row_is_sky`: render a small image with the default sample count, `let pixels = render(20, 10, SAMPLES);`, and keep the assertion `pixels[0].z > pixels[0].x` with its message.
- New: `src/main.rs` - `a_render_with_samples_repeats_itself_for_the_same_seed`: `let first = render(16, 8, 4); let second = render(16, 8, 4); assert_eq!(first, second);` (1024 rays across the two renders, a small image, proves the jittered multi-sample path stays reproducible under the fixed seed).
- Deleted: none.
- Budget: 1 new test function, 1 adapted, 0 deleted (REPO-RULES §3a cap is 3, not a quota).
- Fast gate: `~/.cargo/bin/cargo test`, then `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because the render loop changed; agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the default render of 200x100 pixels at 16 samples finishes in seconds.

**Acceptance test:**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a3.ppm` and again `~/.cargo/bin/cargo run --release > /tmp/opencode/a3-repeat.ppm`; `cmp /tmp/opencode/a3.ppm /tmp/opencode/a3-repeat.ppm` must print nothing (same bytes).
  2. Convert for viewing with a throwaway stdlib script in `/tmp/opencode` (never committed or added to the repository). Write `/tmp/opencode/ppm2png.py` unless it already exists there with this content:
     ```python
     import struct, sys, zlib

     def read_ppm(path):
         tokens = []
         with open(path) as handle:
             for line in handle:
                 tokens.extend(line.split("#", 1)[0].split())
         assert tokens[0] == "P3"
         width, height, top = int(tokens[1]), int(tokens[2]), int(tokens[3])
         values = [int(v) for v in tokens[4:]]
         assert top == 255 and len(values) == width * height * 3
         return width, height, values

     def chunk(kind, data):
         return (struct.pack(">I", len(data)) + kind + data
                 + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF))

     width, height, values = read_ppm(sys.argv[1])
     raw = b"".join(
         b"\x00" + bytes(values[y * width * 3 + x * 3 + c]
                         for x in range(width) for c in range(3))
         for y in range(height)
     )
     with open(sys.argv[2], "wb") as out:
         out.write(b"\x89PNG\r\n\x1a\n")
         out.write(chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)))
         out.write(chunk(b"IDAT", zlib.compress(raw)))
         out.write(chunk(b"IEND", b""))
     ```
     Run `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a3.ppm /tmp/opencode/a3.png`, then open
     `/tmp/opencode/a3.png` with the file-read image viewer.
  3. Expected picture: the same scene as the previous phase (sky gradient, grey ground, matte red-brown centre sphere, grey metal sphere on the right, small glass sphere on the left showing a refracted upside-down sky and ground). The silhouettes of the spheres against the sky, the horizon and the sphere-on-ground contacts are now smooth instead of one-pixel speckled grain; no black holes or NaN speckles appear.
- If step 2's viewer is unavailable, say so and report the failure instead of claiming the image looks right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `render` has signature `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`, `SAMPLES` is `16`, and `main` passes `SAMPLES`.
- [ ] Each pixel averages exactly `samples` rays whose `u` and `v` are jittered inside that pixel from the one `Rng::new(SEED)`; no other randomness source or generator exists.
- [ ] `ray_colour`, `scene`, `Camera`, `to_byte`, `write_ppm`, the scene objects, the bounce limit and gamma are unchanged; no command-line parsing was added.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 1 added, 1 adapted and 0 deleted test functions.
- [ ] `docs/requirements.md`, `README.md` and the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` are still accurate with no page edit needed; no new or changed page or comment refers to a plan (the pre-existing `src/vec3.rs` comment stays recorded in `docs-pass.md` for the release).
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line); the two-step render check above is the acceptance evidence.
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen contract only) and flip the `full-plan.md` A3 row to `done`.

**Exit:** each pixel averages 16 jittered samples from the one seeded generator by default, the render stays byte-identical between runs, and the rendered image has smooth edges on every object.
