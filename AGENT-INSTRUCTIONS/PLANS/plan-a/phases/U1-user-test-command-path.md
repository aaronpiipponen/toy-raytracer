## Phase U1 - User-test command path

**Status:** active.
**Depends on:** none.
**Scope:** make the commands the user test tells the tester to run resolve in the tester shell. The seed's `cli` allowlist and the command lines quoted in the story steps name the toolchain by the path the gate note already uses. No product code, test, dependency or behavior changes.
**Gate level:** minimal - the phase edits one workspace configuration array and command strings in story prose. The minimal gate still requires the changed commands to run, because the edit changes commands and examples.
**Simplicity statement:** the phase adds no wrapper script, PATH export, alias, symlink or second command family. A shell whose `HOME` is not the account that owns `~/.cargo/bin`, or that lacks the binary there, keeps failing with a clear `command not found`, which is outside this phase. Nothing is deleted.

**Current state (verified):**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json:7` - `"cli": ["cargo test", "cargo build", "cargo run --release"],` with `cli_timeout_ms` 600000, `max_pairs` 2, `min_free_gib` 4, `settle_ms` 1000 and `locks` empty. The `_comment` on line 2 says `cli` names the exact commands a tester may run with `tester_cli`.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:3-4` - states that Cargo and its tools live in `~/.cargo/bin`, and to call `~/.cargo/bin/cargo` when `cargo` is not on `PATH`.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/report.md:11-17` - P1: every story command exits 127 with `/bin/sh: cargo: command not found`; the report labels it a test-environment gap and records its status as candidate. `full-plan.md:88-90` records the user's approval of P1 as real and non-interactive.
- `.../rendering/render-reproducibly/B.md:7,11,17` - `cargo test` once and `cargo run --release` twice.
- `.../rendering/see-the-fixed-scene/B.md:8,12` - `cargo build` and `cargo run --release`.
- `.../rendering/see-the-three-materials/B.md:8,10` - `cargo build` and `cargo run --release`.
- `~/.cargo/bin/cargo` is a rustup symlink, and `/bin/sh -c '~/.cargo/bin/cargo --version'` prints `cargo 1.96.0`; `/bin/sh` expands `~` to `/home/opc` from `HOME`.
- `/bin/sh -c '~/.cargo/bin/cargo run --release > /tmp/opencode/u1-probe.ppm'` exits 0; the output starts `P3`, `200 100`, `255` and holds 20003 lines (three header lines and 20000 pixel lines).

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` - the exact `cli` array and every other key, so only the three command strings change.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:1-4` - the toolchain path this phase follows.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/report.md` - P1 and its candidate status; the approval is in `full-plan.md:88-90`.
- The three `.../rendering/*/B.md` files - the exact command lines listed above.
- The three `.../rendering/*/A.md` files - the story goals, which stay unchanged.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md:88-138` - the approval record and the settled U1 scope, the exact three command strings and the MUST NOT list.

**Build plan:**
1. Load the `my-workflow` skill before touching the seed. `AGENT-INSTRUCTIONS/LOCAL/user-test.json` is a workspace `LOCAL/` slot and is workflow material, so the plugin holds the edit until that skill is loaded. This is a content change inside the existing structure, so edit only this workspace's copy and leave the workflow repository's `setup/local.example/user-test.json` template unchanged. Use the `edit` tool, never a shell command that writes into the instruction tree.
2. `AGENT-INSTRUCTIONS/LOCAL/user-test.json:7` - replace the `cli` array with exactly `["~/.cargo/bin/cargo test", "~/.cargo/bin/cargo build", "~/.cargo/bin/cargo run --release"]`. Keep every other key and the `_comment` unchanged. The exact strings are fixed by the approved U1 scope in `full-plan.md`, so no extra approval question is needed; show the diff in the closing report.
3. `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/render-reproducibly/B.md` - line 7 `cargo test` -> `~/.cargo/bin/cargo test`; lines 11 and 17 `cargo run --release` -> `~/.cargo/bin/cargo run --release`. Keep the step text, step order and expected results identical.
4. `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/see-the-fixed-scene/B.md` - line 8 `cargo build` -> `~/.cargo/bin/cargo build`; line 12 `cargo run --release` -> `~/.cargo/bin/cargo run --release`.
5. `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/see-the-three-materials/B.md` - line 8 `cargo build` -> `~/.cargo/bin/cargo build`; line 10 `cargo run --release` -> `~/.cargo/bin/cargo run --release`.
6. Reread all four changed files and confirm the seed array and all seven command lines in the three `B.md` files use the same three strings with no bare `cargo` left in them.

**Callers / wiring to update:**
- The `/user-test` command and its `tester_cli` tool read the seed's `cli` array literally and only allow a command that matches an entry, so each story command must equal its allowlist entry character for character.
- `tester_cli` runs each command through `/bin/sh` in the plan worktree, so the leading `~` expands to `/home/opc` from `HOME`.
- No source caller, import or route changes.

**Config / schema / migrations:**
- Changes only the three values in the existing `cli` array of `AGENT-INSTRUCTIONS/LOCAL/user-test.json`. No key is added or removed.
- Retained records and their named consumer/owner: none.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` - changed: the three `cli` entries name the toolchain through `~/.cargo/bin/cargo`.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/render-reproducibly/B.md` - changed: three command lines use the toolchain path.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/see-the-fixed-scene/B.md` - changed: two command lines use the toolchain path.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/see-the-three-materials/B.md` - changed: two command lines use the toolchain path.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Load the `my-workflow` skill before editing `AGENT-INSTRUCTIONS/LOCAL/user-test.json`; edit the workspace copy only, never the workflow repository's `setup/local.example/user-test.json`.
- Do not change product code, tests, `Cargo.toml`, `docs/requirements.md` or `README.md`.
- Do not add a wrapper script, PATH export, alias, symlink, second command family or dependency.
- Do not change the story outcomes, expected results, step order or step wording; only the command strings move.
- Do not edit `report.md` or any `report-A.md`/`report-B.md`; they are the run's evidence.
- Do not edit `AGENT-INSTRUCTIONS/LOCAL/gates.md`; it already states the toolchain path.
- Do not edit the `full-plan.md` status row; the plan orchestrator flips `UT` after the evidence.
- Keep the seed `cli` array and all seven command lines in the three `B.md` files identical.
- Do not start another user test, and do not infer the user's acceptance from this phase.
- Do not use the `question` tool; return `BLOCKED` with the specific issue instead.

**Tests:**
- New/changed/deleted: none. The phase changes no product code or behavior, and the minimal gate proves the edited commands by running them. REPO-RULES §3a: zero new test functions.
- Fast gate: reread the four changed files; `python -m json.tool AGENT-INSTRUCTIONS/LOCAL/user-test.json`; `git -C .. diff --check`, run from the plan worktree, whose `..` is the workspace root repository at `/home/opc/projects/toy-raytracer-runs/run007/serial` that owns `AGENT-INSTRUCTIONS/` (the product worktree does not track those files).
- Conditional gates: none. The rendered-image gate applies only when the render loop, a material, the camera or the output format changes, and none does.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run from the plan worktree `/home/opc/projects/toy-raytracer-runs/run007/serial/plan-a`.
- 1. `/bin/sh -c '~/.cargo/bin/cargo test'` - expect exit 0 with the project's tests passing.
- 2. `/bin/sh -c '~/.cargo/bin/cargo build'` - expect exit 0 and no error text.
- 3. `/bin/sh -c '~/.cargo/bin/cargo run --release > /tmp/opencode/u1-render.ppm'` - expect exit 0; `head -3` shows `P3`, `200 100`, `255`, and `wc -l` reports 20003.
- 4. Confirm the seed's `cli` array holds exactly `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build` and `~/.cargo/bin/cargo run --release`, and that all seven command lines across the three `B.md` files match those three strings.
- No separate user test is required; the plan orchestrator marks `UT` done after this evidence.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `my-workflow` was loaded before the seed edit, and only the workspace copy of `user-test.json` changed.
- [ ] The seed `cli` array and all seven command lines in the three `B.md` files are the same three `~/.cargo/bin/cargo` strings, and no bare `cargo` command remains in them.
- [ ] Only the seven command lines and the three `cli` entries changed; story outcomes, reports, `gates.md`, product code and `full-plan.md` are untouched.
- [ ] `python -m json.tool AGENT-INSTRUCTIONS/LOCAL/user-test.json` and `git -C .. diff --check` pass.
- [ ] Named tests pass: not applicable, no test functions added or changed (REPO-RULES §3a); the receipt states functions added/deleted as 0/0.
- [ ] Fast phase gate and justified affected conditional gates from `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass; no slow gate applies.
- [ ] The acceptance commands each exit 0 under `/bin/sh`, and the render shows the `P3` / `200 100` / `255` header and 20003 lines.
- [ ] No `docs/` page needs an update, because no product behavior changes.
- [ ] Revision-bound verification receipt exists: it names the plan worktree HEAD (base equals head, because no product file changes), the four changed paths and the four command results. The workflow plugin commits the workspace root; no product commit is created.
- [ ] On passing evidence: compress this file into `phases/done/U1-user-test-command-path.md` (frozen contract only) and flip the `full-plan.md` `U1` row to `done`, then mark `UT` done.
- [ ] `REVIEW AND ADVANCE` continues in the same session only if a later phase exists; otherwise report the plan state.

**Exit:** the seed and the three story files name the same three runnable commands, and each is proven to exit 0 in the `/bin/sh` the tester uses.
