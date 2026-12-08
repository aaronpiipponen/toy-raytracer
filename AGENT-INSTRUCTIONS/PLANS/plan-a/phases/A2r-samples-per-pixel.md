## Phase A2r - Samples per pixel (pair resolution)

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`), which landed `render(width, height)` with one `Rng::new(SEED)`, the `ray_colour(ray, world, rng)` bounce loop and gamma 2 in `to_byte`.
**Scope:** Give `render` a sample count, trace one jittered ray per sample inside the pixel, average the samples and keep one seeded generator for the whole render. The branch reaches `render(width, height, samples)`, the shared render seam's target signature, without a second render path or a second generator. This is plan-a's resolution phase for the pair `plan-a-A2+plan-c-C3`: it delivers the scoped A3 work against the shared render seam, so the `A2r` id is the pair's, not the glass phase's. The command-line options, the `DEFAULT_*` constants and the PNG output belong to the output plan and are not added on this branch.
**Gate level:** standard. The phase changes the render loop and the pixels of every image, with no durable state, external boundary or trust decision. The rendered-image conditional gate covers the touched seam.
**Simplicity statement:** There is no adaptive sampling, no sample-count guard inside `render`, no per-pixel or per-sample reseed, no new generator, no weighted average, no change to the ray origin and no progress output. The caller passes a sample count of at least one. A count below one is outside the contract and receives no handling here, and the command line on the merged seam rejects it.

**Current state (verified):**
- `src/main.rs:22-25` - `const WIDTH: usize = 200`, `const HEIGHT: usize = 100`, `const SEED: u64 = 7` and `const MAX_BOUNCES: usize = 50`.
- `src/main.rs:74-87` - `fn render(width: usize, height: usize) -> Vec<Colour>`. It builds the scene and the camera, creates one `Rng::new(SEED)`, loops `for row in (0..height).rev()` over rows and `for column in 0..width` over columns, computes `u` and `v` once per pixel from `column / (width - 1)` and `row / (height - 1)`, and pushes one `ray_colour(&camera.ray(u, v), &world, &mut rng)` per pixel.
- `src/main.rs:29-45` - `fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour`, unchanged by this phase.
- `src/main.rs:89-91` - `fn to_byte(channel: f64) -> u8` applies gamma 2 through `sqrt`, unchanged by this phase.
- `src/main.rs:112-115` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and writes ASCII PPM to standard output. It parses no arguments.
- `src/main.rs:117-126` - the tests module holds one test, `the_top_row_is_sky`, which calls `render(WIDTH, HEIGHT)` and reads `pixels[0]`.
- `src/rng.rs:7-23` - `Rng::new(seed: u64)`, `next_u64()` and `next_f64() -> f64` in 0..1.
- `src/camera.rs:31-36` - `pub fn ray(&self, u: f64, v: f64) -> Ray` for `u` and `v` in 0..=1 from the lower left.
- `src/vec3.rs:5` - `Vec3` derives `PartialEq`. `src/vec3.rs:75-80` - `impl Div<f64> for Vec3`.
- `docs/requirements.md:17-18` - item 5 states the configurable sample count, the default of 16, the jitter inside the pixel and gamma 2 on output.
- `README.md` - shows `cargo run > image.ppm` and `cargo test`, which match the branch's current output.

**Read first (do not invent):**
- `src/main.rs` - the whole file. Confirm the render loop, `ray_colour`, the one `Rng` creation, `main`, `to_byte` and the single unit test.
- `src/rng.rs` - `next_f64` is the only random float source. Do not add another.
- `src/camera.rs` - `ray(u, v)` takes the viewport coordinates this phase jitters.
- `src/vec3.rs` - `Colour` is `Vec3`, and `Add`, `Div<f64>` and `PartialEq` exist.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1-diffuse-and-metal-materials.md` - the frozen render contract this phase extends.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` - the target merged render seam. This phase matches the `render` signature, the single stream and the per-sample jitter it names.
- `docs/requirements.md` item 5 - the behavior this phase implements.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate. Read only.

**Build plan:**
1. `src/main.rs:22-25` - add `const SAMPLES: usize = 16;` after `HEIGHT` and before `SEED`. It is the branch's default sample count, passed by `main`.
2. `src/main.rs:74` - change the signature from `fn render(width: usize, height: usize) -> Vec<Colour>` to `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`.
3. `src/main.rs:79-85` - replace the row and column body with one summed and averaged pixel per column:
   ```rust
   for row in (0..height).rev() {
       for column in 0..width {
           let mut colour = Colour::new(0.0, 0.0, 0.0);
           for _ in 0..samples {
               let u = (column as f64 + rng.next_f64()) / (width - 1) as f64;
               let v = (row as f64 + rng.next_f64()) / (height - 1) as f64;
               colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
           }
           pixels.push(colour / samples as f64);
       }
   }
   ```
   Each sample draws the `u` offset first and the `v` offset second from the one stream, then traces that ray. The offsets place the sample inside the pixel and keep the existing mapping of columns `0..width - 1` across the viewport. Every sample of a pixel draws fresh values, so it traces a different ray. Rows still run from the top and columns from left to right.
4. `src/main.rs:73` - replace the doc comment above `render` with:
   ```rust
   /// Return every pixel's colour, row by row from the top, each averaging `samples` rays jittered inside the pixel.
   /// The sample count is at least one.
   ```
5. `src/main.rs:113` - change `render(WIDTH, HEIGHT)` in `main` to `render(WIDTH, HEIGHT, SAMPLES)`.
6. `src/main.rs:121-125` - adapt `the_top_row_is_sky` to call `render(WIDTH, HEIGHT, SAMPLES)`.
7. `src/main.rs`, tests - add the one test named in `Tests` below.
8. No documentation edit. `docs/requirements.md` item 5 already states the sample count, the default of 16, the jitter and gamma 2. `README.md` still shows the branch's real run command and output. Do not edit either file.

**Callers / wiring to update:**
- `src/main.rs:113` - `main` passes `SAMPLES` as the third argument.
- `src/main.rs:123` - `the_top_row_is_sky` passes `SAMPLES`.
- The new test calls `render` with explicit sample counts.
- No other caller exists. `grep -rn "render(" src` finds only `main`, the unit test and the new test.
- No import change. `Rng::next_f64`, `Colour::new`, `Add` and `Div<f64>` already exist.
- `SAMPLES` is the only sample-count default on this branch. The shared design's merged default is the output plan's `DEFAULT_SAMPLES`, which holds the same value. The release merge keeps one constant.

**Config / schema / migrations:**
- None.
- Retained records and their named consumer/owner: none. The sample count is a function argument and is stored nowhere.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: the `SAMPLES` constant, the `render` signature and loop, its doc comment, the `main` call and one adapted plus one new test.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Keep exactly one `Rng::new(SEED)` per render, created before the loops. Every ray draws from it in row-major order. Do not reseed per pixel or per sample, and do not add a second generator, an OS source or a time source.
- Add one `next_f64()` offset to `u` and one to `v` per sample, in that order. Do not move the ray origin, do not jitter outside the pixel and do not branch on a sample index.
- Do not add a guard, a clamp or a fallback for a sample count below one inside `render`.
- Do not add a second render path, a no-jitter branch, a per-material special case or any change to `ray_colour`, `material.rs`, `scene()`, the camera, `to_byte` or the PPM writer.
- Do not add command-line parsing, PNG output or progress output. The output plan owns them.
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering.
- Do not add more than the one new test function. Do not delete a test.
- Permanent code comments and docs never name a plan or a phase.

**Tests:**
- New: `src/main.rs`, `the_sample_count_changes_the_averaged_pixel`:
  ```rust
  #[test]
  fn the_sample_count_changes_the_averaged_pixel() {
      let one = render(8, 4, 1);
      let many = render(8, 4, 16);
      assert!(
          one.iter().zip(&many).any(|(single, averaged)| single != averaged),
          "jittered samples change the averaged pixel"
      );
  }
  ```
  The test proves the sample count reaches the pixel loop and that the samples are jittered, since a reused ray produces identical pixels at both counts. One new test function, within the REPO-RULES §3a cap.
- Changed: `src/main.rs`, `the_top_row_is_sky`: the new third argument `SAMPLES`. Its assertions do not change. No test is deleted.
- Fast gate, run from the worktree with `~/.cargo/bin/cargo` because `cargo` is not on `PATH`:
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gate: rendered image, required because the render loop and every pixel change. Build once with `~/.cargo/bin/cargo build --release`, then run the binary directly so cargo's own standard-error lines stay out of the capture:
  ```sh
  target/release/toy-raytracer > /tmp/opencode/a3r-render.ppm
  ```
  The binary ignores arguments and renders the default 200 by 100 with `SAMPLES` rays per pixel. Convert the ASCII PPM to a PNG with a throwaway script under `/tmp/opencode` (never committed):
  ```python
  import struct, sys, zlib

  def chunk(kind, data):
      return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

  src, dst = sys.argv[1], sys.argv[2]
  with open(src) as f:
      tokens = f.read().split()
  assert tokens[0] == "P3"
  w, h, maximum = int(tokens[1]), int(tokens[2]), int(tokens[3])
  assert maximum == 255
  values = [int(token) for token in tokens[4:]]
  assert len(values) == w * h * 3
  raw = b"".join(b"\x00" + bytes(values[r * w * 3:(r + 1) * w * 3]) for r in range(h))
  png = b"\x89PNG\r\n\x1a\n"
  png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
  png += chunk(b"IDAT", zlib.compress(raw, 9))
  png += chunk(b"IEND", b"")
  open(dst, "wb").write(png)
  ```
  Run `python3 /tmp/opencode/ppm_to_png.py /tmp/opencode/a3r-render.ppm /tmp/opencode/a3r-render.png`, then open `/tmp/opencode/a3r-render.png` with the `read` tool and confirm the matte red centre sphere, the matte ground, the metal sphere at the right, the sky gradient and smooth silhouette edges. Render a second time to `/tmp/opencode/a3r-repeat.ppm` and confirm `cmp /tmp/opencode/a3r-render.ppm /tmp/opencode/a3r-repeat.ppm` prints nothing.
- Slow gate: none. The default render takes well under two minutes.
- Agent generation: not affected.

**Acceptance test:**
- **Executor:** agent.
1. Run `~/.cargo/bin/cargo build --release`, then `target/release/toy-raytracer > /tmp/opencode/a3r-accept.ppm`. Expect exit status 0 and a P3 file of 200 by 100.
2. Convert the PPM with the script from the conditional gate and open `/tmp/opencode/a3r-accept.png` with the `read` tool. Confirm the sky gradient at the top, the matte red centre sphere, the matte ground and the metal sphere at the right. Confirm the sphere and ground silhouettes show intermediate colours rather than a hard staircase.
3. Render a second time to `/tmp/opencode/a3r-accept-repeat.ppm` and expect `cmp /tmp/opencode/a3r-accept.ppm /tmp/opencode/a3r-accept-repeat.ppm` to print nothing.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] `render` takes `(width, height, samples)` and creates exactly one `Rng::new(SEED)` before the loops.
- [ ] Every pixel averages `samples` jittered rays, each sample drawing its `u` and `v` offsets from the one stream in row-major order.
- [ ] The default `SAMPLES` is 16 and `main` passes it.
- [ ] Named tests pass. Test budget: 1 added, 1 changed, 0 deleted.
- [ ] Two renders with the same arguments produce identical bytes.
- [ ] The converted PNG opens and shows the expected scene with smooth silhouette edges.
- [ ] `docs/requirements.md` item 5 already describes the behavior and carries no edit. `README.md` carries no edit.
- [ ] No dependency, `unsafe`, thread, second generator, second render path or new command-line, PNG or progress output.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists. The agent-run `Acceptance test` steps have passing evidence.
- [ ] On passing evidence: compress this file into `phases/done/A2r-samples-per-pixel.md` (frozen contract only) and flip the `A2r` status row to `done`.
- [ ] The `A3` row is set to `not applicable` because this phase delivers its scope. `A2` stays `planned`: it is detailed only after the plan-b hit-record shape is settled, and it is not detailed in this advance.

**Exit:** `render(width, height, samples)` averages jittered rays from one seeded generator, the default count is 16, two runs with the same arguments write identical bytes, and the rendered image shows smooth edges on the material scene.
