## Phase C3 - Progress line

**Status:** done.
**Depends on:** C1 (done).
**Gate level:** standard.

**Frozen contract:**
- `src/main.rs`, `render` - `fn render(width: usize, height: usize, samples: usize, progress: &mut impl Write) -> io::Result<Vec<Colour>>`. After each finished row it writes `\r{completed}/{height} rows` to `progress` and flushes it; after the last row it writes one newline, so the finished line is terminated and later output is not glued onto it. The loops, the per-pixel sampling and the returned pixels are unchanged.
- `src/main.rs`, `run` - locks standard error once, passes it to `render`, and propagates a progress write error with `?` through `io::Result` to `main`'s existing error branch, which prints `error: <message>` and exits with status 1. Nothing is written to standard output, and no progress byte enters the image file or the image bytes.
- The two unit tests pass `&mut io::sink()` as the progress writer; their assertions are unchanged. One integration test, `tests/cli.rs::reports_row_progress_on_standard_error_only`, asserts a successful small render has an empty standard output, non-empty standard error, one terminating newline and no second newline, which proves the rows share one overwritten line. Progress wording and refresh cadence are deliberately not asserted.
- No option, timing, throttling, percentage or quiet mode was added; no module, dependency, thread or stored log was added.
- `README.md`, `docs/requirements.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged; item 13 already stated the behaviour and the run example stayed correct.

**Decisions later phases rely on:**
- `render` is the one render loop and the seam later sampling and scattering work extends; it now also owns the progress write, so no caller adds a second progress path.
- Standard output stays empty on a successful render; transient progress is standard-error output only and is stored nowhere.

**Verification that proved it:** `cargo build`, `cargo test` (5 unit and 4 integration tests), `cargo clippy -- -D warnings`, `cargo fmt --check` and `git diff --check` passed on `32938e6..e000d66`. The targeted `cargo test --test cli reports_row_progress_on_standard_error_only` passed. The rendered-image gate at 80 by 40 and 4 samples produced byte-identical before/after PNGs (same sha256), standard error showed one overwritten line ending in one newline, and the PNG opened showing the sphere and sky. Standard output was empty at 80 by 40. One test function was added, two changed and none deleted.

**Carry-over into Z1:** none.
