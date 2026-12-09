## Phase Z1 - Closing survey and user acceptance (done)

**Status:** done.
**Gate level:** minimal.

**Outcome:** the closing survey of the output plan ran read-only. Four area scouts covered the PNG
writer, the command line and settings, the render loop and progress line, and the touched
documentation; one independent cross-check verified every claim. The dated note is
`AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-08.md`, surveyed at commit
`8e38d28b558da9a29e48299af8f6b9f0c46d61e6`. The user accepted the note and the two acceptance
renders on 2026-12-08; no finding was rejected and no fix was requested.

**Frozen contract for later phases:**
- No behavioural defect was found in the output work. Remaining items are minor test-coverage
  observations only: exact exit-status assertion, unknown `--format`, out-of-range width/height, and
  the no-argument defaults are covered by agent runs rather than tests.
- The shared rendered-image fallback sentence in `AGENT-INSTRUCTIONS/LOCAL/gates.md` stays a release
  item recorded in `docs-pass.md`; the deferral now says to delete that sentence, keep the PNG
  command, and treat PPM as available through `--format ppm` or a `.ppm` path.
- The seed `user-test.json` command list now checks the file-based PNG/PPM output and the bad-option
  exits; the change is recorded in `autonomous-decisions.md`.
- Product code, tests, configuration and documentation were not changed by this phase.

**Later phases inherit:** the plan's `UT` row follows this phase; the user runs `/user-test`, and only
approved non-interactive problems get a remediation phase.
