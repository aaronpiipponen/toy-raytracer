## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Depends on:** C1 and C3.

**Frozen survey result:**
- The closing survey ran on revision `07d90af25bfea21fa413b54ffbe7a83740b76bbf` with four parallel
  read-only area scouts, one independent cross-check, and an orchestrator-written note at
  `findings/closing-survey-2026-12-08.md`.
- Requirements 11, 12 and 13 pass with no behavioral defect. The survey render is a valid 80 by 40
  8-bit RGB PNG showing the sphere over the blue-to-white sky gradient; exit status 0, empty standard
  output, progress to 100% on standard error with a final newline.
- The user accepted the survey results and the rendered image on 2026-12-08.
- Accepted follow-ups, carried by one remediation phase (R1): the `ray_colour` doc comment opens with
  an imperative sentence; the rejection test asserts the usage line; the test asserts one independent
  checksum known vector; the format test checks the full eight-byte PNG signature. No new test
  function and no product behavior change.
- Deferred to the release: pre-existing documentation style in `docs/requirements.md` and the README
  fence tag; British spelling in prose; the stale workspace agent descriptions in
  `AGENT-INSTRUCTIONS/LOCAL/project.md` and `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Already deferred to the release in `docs-pass.md`: the `gates.md` rendered-image fallback sentence.
- The `UT` row stays `ready`; the plan is not closed or archived here. The release closes it after the
  user test and its remediation.
