## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Gate level:** minimal.
**Frozen at:** commit `9167690` on branch `plan-c` (surveyed range `e180476..9167690`).

**Frozen contract:**
- The dated closing survey is `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-06.md`. It records the surveyed range `e180476..9167690`, the head `9167690`, a clean worktree at survey start, and keeps the Z1r `Release merge resolution` section intact.
- The survey ran the binding method: four read-only area `ops-scout` returns (PNG writer; command line and settings; render loop and progress line; tests and documentation) and one independent cross-checking `ops-scout`. Every confirmed finding was checked claim by claim; the cross-check also replaced two overstated coverage claims with the real gaps.
- Result: no product defect. Plan-c meets requirements 11 to 13 and the three hard invariants, and shows no drift from the plan's binding design rules. The note records eight confirmed minor test-proof, coverage and documentation findings, three claims judged overstated or not defects, the out-of-scope `gates.md` observation, a clean complexity/duplication/dead-code/records review, the test budget (3 test functions added in C1 at the cap, 0 in C3), the documentation review, and a four-item user-review list.
- The evidence render went through the real command line: `cargo run --release -- --output /tmp/opencode/survey-final.png` exited 0 with empty standard output, the progress line ran on standard error and ended with a newline at `100%`, and the file is a valid 400 by 200 8-bit RGB PNG showing the sphere over the sky gradient.
- The user accepted the survey findings and the rendered result on 2026-12-06. The release is asked to resolve the `gates.md` rendered-image wording (finding 8) and its `docs-pass.md` item; the note's remaining minor test-proof, coverage and documentation findings are accepted to wait and need no phase.
- Nothing was fixed in this phase. No product, test, configuration or permanent documentation file changed; `docs-pass.md` keeps its release item.
- The plan is not archived. Closure belongs to the release, which clears `docs-pass.md`.
- Test budget: 0 test functions added, 0 changed, 0 deleted. No cargo gate was rerun on unchanged code.
