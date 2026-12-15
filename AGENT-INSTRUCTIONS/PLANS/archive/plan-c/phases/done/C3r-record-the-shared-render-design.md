## Phase C3r - Record the shared render design

**Status:** done.
**Depends on:** C1 (`phases/done/C1-png-writer-and-command-line.md`), C3 (`phases/done/C3-progress-line.md`).
**Gate level:** minimal.

**Frozen contract:**

- Branch `plan-c` carries plan-c's side of the shared render design with no code change from this phase: `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` in `src/main.rs` averages `samples` rays per pixel, and `DEFAULT_SAMPLES = 16` is the single sample-count default behind `Settings`.
- The render loop reports row progress on standard error inside `render` (per-row write and flush, then a terminating newline), per the C3 contract.
- Channel conversion is the single shared `pub(crate) to_byte` in `src/main.rs`, called by `write_ppm` and by `png::write_png` in `src/png.rs`. Both output formats carry identical bytes from it.
- The output path is the single `Settings`/`run`/`main` path: file output as PNG or PPM, usage plus exit 2 on bad input, exit 1 on a write error, standard output clean.
- Jitter, scattering, the seeded generator and gamma in `to_byte` are plan-a items that arrive at the release merge. The `rng` module is present and unused on this branch, so `#[allow(dead_code)]` on `mod rng` stays until the merge gives it a caller.

**Invariants later phases depend on:**

- No dependency in `Cargo.toml`, single-threaded, no `unsafe`, deterministic bytes for the same options.
- Textual conflicts at the release merge resolve per the shared design points for the signature, progress, gamma, scene, and output path; this branch claims no code beyond the items above.
