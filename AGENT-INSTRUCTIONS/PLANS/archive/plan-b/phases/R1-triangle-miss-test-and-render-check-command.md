## Phase R1 - Triangle miss test and render check command

**Status:** active.
**Depends on:** B2 (planes and triangles), B3 (bounding boxes), Z1 (closing survey) and the user-test report at `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/report.md`.
**Scope:** the two approved non-interactive user-test problems. P1 adds the missing ray-misses-a-triangle test and corrects the story's expected test count. P2 adds one configured tester command that prints the triangle region compactly and rewrites the render story step to use it.
**Gate level:** standard - the change is one test plus tester configuration and story text, with bounded, non-sensitive behavior.
**Simplicity statement:** the phase adds no product feature, no command-line option, no PNG writer, no dependency and no second code path. The triangle reporter is a story check expressed as one configured shell command, not product code. Nothing is deleted.

**Current state (verified):**
- `src/triangle.rs:70-91` - the test module holds one test, `a_ray_hits_the_triangle_with_barycentric_coordinates`, which covers a hit only. `Triangle::hit` at `src/triangle.rs:26-52` returns `None` for `u` outside `0.0..=1.0`, for `v < 0.0`, for `u + v > 1.0` and for `t` outside the range.
- `src/plane.rs:67-73` - `a_ray_parallel_to_the_plane_misses` is the miss-test style the suite follows.
- `src/main.rs:93-109` - the crate keeps its unit tests inside each module. `cargo test` currently runs 13 test functions.
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` - `cli` is `["~/.cargo/bin/cargo test", "~/.cargo/bin/cargo build", "~/.cargo/bin/cargo run --release"]`, and `cli_timeout_ms` is `600000`. The harness runs each entry through `/bin/sh` (`AGENT-INSTRUCTIONS/PLANS/archive/plan-a/phases/done/R1-user-test-cli-environment.md`).
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/check-the-geometry/run-the-program-checks/A.md:9-13` already states that the suite checks "a ray that misses a triangle".
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/check-the-geometry/run-the-program-checks/B.md:20-22` expects `test result: ok. 13 passed; 0 failed`.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/render-the-scene/render-the-fixed-scene/B.md` Step 5 asks the tester to find the triangle in the full `cargo run --release` output, which the tester tool truncates after about two pixel rows.
- The fixed scene renders 20003 PPM lines: line 1 `P3`, line 2 `200 100`, line 3 `255`, then 200 x 100 pixel lines. The lilac triangle colour `127 91 250` appears on picture rows 21 to 49, columns 130 to 154, with 362 pixels in total. Row 21 holds 1 pixel at column 149. Row 49 holds 25 pixels from column 130 to column 154.

**Read first (do not invent):**
- `src/triangle.rs` - `Triangle::new(a, b, c)`, `impl Hittable for Triangle` and the existing test module, so the missing test reuses the existing triangle fixture and miss style.
- `src/plane.rs:67-73` - `a_ray_parallel_to_the_plane_misses`, the miss-test naming and assertion shape.
- `src/ray.rs` - `Ray::new(origin, direction)` and `Ray::at(t)`.
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` - the exact `cli` array and the `_comment` that describes it.
- `AGENT-INSTRUCTIONS/PLANS/archive/plan-a/phases/done/R1-user-test-cli-environment.md` - the frozen contract that the tester runs each `cli` entry through `/bin/sh` and that `cli` is the only seam for tester commands.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/check-the-geometry/run-the-program-checks/B.md` - the step that states the expected test count.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/render-the-scene/render-the-fixed-scene/B.md` - the triangle step and the closing exit-code step.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast phase gate commands.
- `docs/requirements.md:23-30` - geometry requirements 7 to 10. This phase changes neither the behavior nor the requirements.

**Build plan:**

1. `src/triangle.rs`, tests module - add one test after `a_ray_hits_the_triangle_with_barycentric_coordinates`:

   ```rust
   #[test]
   fn a_ray_beside_the_triangle_misses() {
       let triangle = Triangle::new(
           Vec3::new(0.0, 0.0, -1.0),
           Vec3::new(1.0, 0.0, -1.0),
           Vec3::new(0.0, 1.0, -1.0),
       );
       let ray = Ray::new(Vec3::new(0.75, 0.75, 0.0), Vec3::new(0.0, 0.0, -1.0));
       assert!(triangle.hit(&ray, 0.001, f64::INFINITY).is_none());
   }
   ```

   The ray crosses the triangle's plane at barycentric `u = 0.75`, `v = 0.75`, so `u + v > 1.0` and the hit is `None`. Change no line of `Triangle::hit` or `Triangle::bounding_box`.

2. `AGENT-INSTRUCTIONS/LOCAL/user-test.json`, `cli` - append one fourth entry. The exact string is:

   ```text
   ~/.cargo/bin/cargo run --release | awk 'NR == 2 { width = $1; height = $2 } NR > 3 { row = int((NR - 4) / width); if ($1 == 127 && $2 == 91 && $3 == 250) { count[row]++; col = (NR - 4) % width; if (!(row in first) || col < first[row]) first[row] = col; if (!(row in last) || col > last[row]) last[row] = col } } END { for (row = 0; row < height; row++) if (count[row] > 0) { print "row", row ":", count[row], "columns", first[row], "to", last[row]; total += count[row] } print "total:", total }'
   ```

   Keep the JSON string on one line, with the inner double quotes escaped as JSON requires and no trailing shell quote. Leave every other key and the `_comment` text unchanged. Derive the width and height from PPM line 2 rather than hardcoding 200 and 100.

3. `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/check-the-geometry/run-the-program-checks/B.md`, Step 3 - make both statements in the step expect 14. Change the summary literal `test result: ok. 13 passed; 0 failed` to `test result: ok. 14 passed; 0 failed`, and change the sentence that follows it to `The command reports 14 checks passed and none failed.` Change no other step of the file. `A.md` already names the triangle-miss check and stays unchanged.

4. `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/render-the-scene/render-the-fixed-scene/B.md` - replace Step 5 and Step 6 with these exact sections. The command in Step 5 is character-identical to the fourth `cli` entry:

   ````markdown
   ## Step 5

   Run the command `~/.cargo/bin/cargo run --release | awk 'NR == 2 { width = $1; height = $2 } NR > 3 { row = int((NR - 4) / width); if ($1 == 127 && $2 == 91 && $3 == 250) { count[row]++; col = (NR - 4) % width; if (!(row in first) || col < first[row]) first[row] = col; if (!(row in last) || col > last[row]) last[row] = col } } END { for (row = 0; row < height; row++) if (count[row] > 0) { print "row", row ":", count[row], "columns", first[row], "to", last[row]; total += count[row] } print "total:", total }'`.

   Expected: it prints one line for each picture row that holds triangle pixels, in the form `row <number>: <count> columns <first> to <last>`, then a `total:` line. The rows run from 21 to 49, so the block sits in the upper half. The count starts at 1 on row 21 and grows to 25 on row 49, and the columns spread from 149 to the range 130 to 154, so the block widens downward from a point into an upright triangle. The `total:` line reads `362`. The output is short and is not truncated.

   ## Step 6

   Check how the image command from Step 1 ended.

   Expected: exit code 0. The picture is the only output the program itself writes; nothing reports an error.
   ````

5. `docs/` pages - none. The phase changes no product behavior, command-line surface or output format, so `docs/requirements.md` and `README.md` stay correct and unchanged.

**Callers / wiring to update:**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json`, `cli` - the tester harness reads this array. The added entry is the only new way the tester can observe the triangle.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/render-the-scene/render-the-fixed-scene/B.md`, Step 5 - must use the exact fourth `cli` string, because the tester may run only configured commands.
- `src/triangle.rs`, test module - the crate's existing `#[cfg(test)] mod tests` collects the test. No `mod` declaration or import changes.
- `Triangle::hit`, `Triangle::bounding_box`, `src/main.rs`, `src/hittable.rs` and every story other than the two named files - no change.

**Config / schema / migrations:**
- Configuration: `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` gains one entry. No schema, migration or other config key changes.
- Retained records and their named consumer/owner: none.

**Touched files:**
<!-- touched-files:start -->
- `src/triangle.rs` - changed: add the `a_ray_beside_the_triangle_misses` test.
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` - changed: add the compact triangle reporter to `cli`.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/check-the-geometry/run-the-program-checks/B.md` - changed: expect 14 passing tests.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/user-stories/render-the-scene/render-the-fixed-scene/B.md` - changed: verify the triangle through the configured command.
- Adds: one `cli` entry in `AGENT-INSTRUCTIONS/LOCAL/user-test.json`.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Add exactly one test function. Do not add a render test, a second triangle test or any other test.
- Do not change `Triangle::hit`, `Triangle::bounding_box`, `src/main.rs` or product output. The product behavior stays byte-identical.
- Do not add a command-line option, a PNG writer, a wrapper script, a shell profile edit or a second tester command list. `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` is the only seam.
- Do not hardcode 200 and 100 in the reporter command. It reads the dimensions from the image header.
- Do not re-run `/user-test`. Do not edit `user-stories/report.md`, the `UT` status row or the expected story results.
- No dependency in `Cargo.toml`, no `unsafe`, no change to seeded reproducibility or the single rendering thread.
- The story command and the fourth `cli` entry must be identical strings. A mismatch leaves the tester unable to run the step.
- Commit only `src/triangle.rs` on branch `plan-b` in the `plan-b` worktree. Never stage or commit an `AGENT-INSTRUCTIONS/` path from the worktree, because those files live in the shared workspace root and the workflow plugin commits them. Do not touch other plans' files or the release merge.

**Tests:**
- New/changed/deleted: `src/triangle.rs` - `a_ray_beside_the_triangle_misses`: a ray through the triangle's plane outside the barycentric triangle returns `None`. That is one new test function; no test is changed or deleted. The suite grows from 13 to 14 test functions.
- Fast gate: `cargo test` (14 pass), `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`, plus `python -m json.tool AGENT-INSTRUCTIONS/LOCAL/user-test.json`.
- Conditional gates: none. The render loop, materials, camera and output format are unchanged, and `user-test.json` is not an agent model assignment.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
1. From the `plan-b` worktree root, run the fourth `cli` entry exactly as the harness would:

   Read the fourth entry out of the JSON (for example with `python -c`), store it in the shell
   variable `CMD`, and pass `"$CMD"` as one argument. Do not re-wrap the entry in single quotes,
   because the entry itself contains single quotes:

   ```bash
   env -i HOME="$HOME" PATH=/usr/bin:/bin /bin/sh -c "$CMD"
   ```

   Expect exit code 0 and output beginning `row 21: 1 columns 149 to 149`. Expect one line for each row 21 to 49. Expect row 49 to read `row 49: 25 columns 130 to 154` and the last line to read `total: 362`. The output is 30 lines, well inside the tester's output window.
2. Run `cargo test` and confirm `test result: ok. 14 passed; 0 failed` and the name `a_ray_beside_the_triangle_misses` appears as ok.
3. Compare Step 5 of the render story with the fourth `cli` entry and confirm the command strings are identical.
4. `cargo build --release` and `cargo run --release` still exit 0 and emit the unchanged 200 x 100 PPM image. No `/user-test` run.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `cargo test` reports 14 passed and 0 failed, and `a_ray_beside_the_triangle_misses` is listed as ok.
- [ ] The `cli` array holds four entries and the fourth is the exact reporter command, with the file valid JSON.
- [ ] The render story Step 5 command equals the fourth `cli` entry, and its expected rows, counts and total match the command output.
- [ ] The check-the-geometry story expects 14 passed.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a): exactly one test function added, none changed or deleted. The receipt reports functions added and deleted.
- [ ] Fast phase gate and justified affected conditional gates from `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass. No slow gate applies.
- [ ] No `docs/` page needs a change; `docs/requirements.md` and `README.md` still describe the product correctly.
- [ ] `Triangle::hit`, product output and the other story files are unchanged.
- [ ] Safety commit of `src/triangle.rs` on branch `plan-b`, with no `AGENT-INSTRUCTIONS/` path staged or committed from the worktree.
- [ ] Revision-bound verification receipt exists and the acceptance evidence is recorded.
- [ ] On passing evidence: compress this file into `phases/done/R1-triangle-miss-test-and-render-check-command.md` (frozen contract only) and flip the `full-plan.md` R1 row to `done`. The orchestrator marks the `UT` row `done` on the user's instruction, not this phase.
- [ ] `REVIEW AND ADVANCE` continues in the same session and reports the plan state to the orchestrator.

**Exit:** the suite has a passing ray-misses-a-triangle test, both stories state the truthful test count, and the tester can observe the triangle through one configured command that prints rows 21 to 49 and the 362-pixel total.
