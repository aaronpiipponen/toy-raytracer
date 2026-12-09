## Phase C3 - Progress line (done)

**Status:** done.
**Gate level:** standard.

**Outcome:** while rendering, the binary writes the finished-row percentage on one rewriting
standard-error line and terminates the line when rendering ends. Standard output carries nothing and
the same options produce byte-identical image files.

**Frozen contract for later phases:**
- Progress flows from a callback that `render` invokes after each finished row with the
  finished-row count. `run` is the only production caller and turns each count into the percentage
  on standard error, then terminates the line once rendering returns.
- `render` writes nothing itself. A caller that wants no progress passes an empty closure.
- Progress goes only to standard error, for both output formats. Standard output carries no progress
  and no image bytes, and the output file carries no progress.
- The same options produce byte-identical image files. The contract does not change sampling, the
  ray, the scene or the camera.
- The progress line has no option: no timing, throttling, verbosity, quiet or terminal detection
  setting exists.
- `docs/requirements.md` item 13 states the behavior. No `docs/` page and no README change belongs to
  this contract.
- Covering tests: `reports_row_progress_on_standard_error_and_keeps_standard_output_clean` proves
  standard-error progress, clean standard output and a written image. The two `src/main.rs` render
  tests pass a no-op callback.

**Later phases inherit:** progress reporting goes through the `run` seam and the `render` callback.
No second render path exists, and no writer writes progress.
