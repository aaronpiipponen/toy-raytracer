## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Depends on:** C1 and C3 (both done).
**Gate level:** minimal.

**Frozen contract:**
- The closing survey ran at revision `e000d66` on branch `plan-c`: four read-only area
  scouts (PNG writer; command line and settings; render loop, sampling and progress line;
  docs and plan records) and one independent read-only cross-check over every claim. The
  dated note `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/Z1-closing-survey-2026-12-06.md`
  holds the evidence-backed result.
- No product-code, test, documentation, configuration or image defect was found. The only
  plan-record defect was the C1 scoped section still marked `active` while the status
  table said `done`; the orchestrator corrected it in place in `full-plan.md`.
- The acceptance run through the real command line at the defaults wrote a 400 by 200 PNG
  that opened showing the sphere over the blue-to-white sky, standard output was empty,
  standard error held one overwriting progress line ending in one newline, `--format ppm`
  wrote a file starting `P3`, and `--width 1` exited 2 with the usage line and no file.
  The user accepted the survey findings and the rendered result on 2026-12-06.
- The render loop still applies no jitter, scattering or gamma. Requirement 5 and items 1
  to 10 of `docs/requirements.md` describe materials and geometry behaviour that the
  materials and geometry plans own.
- The survey's evidence lines and its judgment of the pre-existing `mod rng`,
  `HitRecord::point` and `Vec3::cross` dead-code allowances as other plans' seams live in
  the dated note; this contract records only their outcome: no defect in this plan's work.

**Verification that proved it:** gate level minimal. The dated note was reread and every
path it names exists. No test or code gate was rerun on the unchanged revision `e000d66`,
where the C3 receipt remains the code evidence. The acceptance commands ran through the
real binary and their observed results are recorded in the note.

**Deferred to the release:**
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate): replace the fallback
  sentence with the real PPM command `cargo run --release -- --format ppm --output
  /tmp/opencode/render.ppm` and keep the PNG command. Recorded in `docs-pass.md`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` (repository map): add `src/png.rs` to the `src/`
  map and leave the modules other plans own to those plans. Recorded in `docs-pass.md`.

**Observations the release does not act on:**
- The PNG decoder in `tests/cli.rs` repeats the writer's CRC-32 and Adler-32 formulas, so
  it cannot catch a shared algorithm error. A real image decoder opened the produced PNG,
  which checks those values.
- The rejected-input integration test asserts a non-zero exit and a non-empty error, not
  the exact exit code 2 or the usage line; the plan forbids testing exact wording. Both
  were observed in the acceptance run.

**Carry-over:** the two `docs-pass.md` items above; nothing else.
