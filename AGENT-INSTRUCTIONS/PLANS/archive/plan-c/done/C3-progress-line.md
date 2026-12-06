## Phase C3 - Progress line

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `9167690` on branch `plan-c` (base `55517b0`).

**Frozen contract:**
- `src/main.rs` holds `fn render(width: usize, height: usize, samples: usize) -> io::Result<Vec<Colour>>`. After each row's columns are finished it writes `\r<percent>%` to `io::stderr()`, where `percent` is `(height - row) * 100 / height`; the first row shows `1%`-or-less and the last shows `100%`. After the final row it writes one newline. Rendering itself is unchanged: the scene, camera, ray, sample loop, pixel values and row order are exactly what C1 produced.
- A failed progress write returns the `io::Error` from `render`; `run` propagates it with `?` into the existing status-1 `error: {error}` path. No progress failure is ignored.
- `run(settings: &Settings) -> io::Result<()>` keeps rendering once and writing once with `fs::write`; it is still the only writer of the image.
- Standard output stays empty during a render, and the image file contains no progress text. The progress line is transient standard-error output only; nothing is stored, logged or hashed.
- `render`'s doc comment records that the share of rows finished is written to standard error as each row ends.
- `src/main.rs`'s unit tests `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` call `render(200, 100, 16).expect("render the scene")` and keep their C1 assertions. Because they call `render`, `cargo test` also emits the progress lines to standard error; that is accepted test noise, not a contract violation.
- Test budget: 0 test functions added, 2 changed, 0 deleted.
- `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `Cargo.toml` and `Cargo.lock` are unchanged. Requirement 13 is satisfied by the behavior above; the rendered-image fallback sentence in `gates.md` remains on the plan's `docs-pass.md` list for the release.
- For identical options the rendered image is byte-for-byte what commit `55517b0` produced (verified at 80 by 40, 4 samples).
