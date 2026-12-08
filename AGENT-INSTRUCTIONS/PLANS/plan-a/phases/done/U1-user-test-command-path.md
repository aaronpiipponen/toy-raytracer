## Phase U1 - User-test command path

**Status:** done.
**Depends on:** none.
**Gate level:** minimal.

**Contract:**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` holds exactly
  `["~/.cargo/bin/cargo test", "~/.cargo/bin/cargo build", "~/.cargo/bin/cargo run --release"]`.
  `_comment`, `max_pairs`, `min_free_gib`, `settle_ms`, `locks` and `cli_timeout_ms` keep their values
  and meaning.
- The seven `Command:` lines across
  `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/rendering/render-reproducibly/B.md` (three),
  `see-the-fixed-scene/B.md` (two) and `see-the-three-materials/B.md` (two) equal those three strings
  character for character. No bare `cargo` command remains in the seed array or the three `B.md`
  files.
- Story steps, step order, expected results, the three `A.md` files, `report.md` and the per-story
  reports, `AGENT-INSTRUCTIONS/LOCAL/gates.md`, product code, tests, `Cargo.toml` and the permanent
  docs are untouched.
- The `/user-test` command and its `tester_cli` tool read the seed `cli` array literally and only
  allow a story command that matches an entry. `tester_cli` runs each command through `/bin/sh` in
  the plan worktree, and `~` expands from `HOME` to the account that owns `~/.cargo/bin/cargo`.

**Verified evidence:**
- `python -m json.tool AGENT-INSTRUCTIONS/LOCAL/user-test.json` parses, and the `cli` array is the
  three toolchain-path strings.
- `/bin/sh -c '~/.cargo/bin/cargo test'` exits 0 with the project's 12 tests passing;
  `/bin/sh -c '~/.cargo/bin/cargo build'` exits 0.
- `/bin/sh -c '~/.cargo/bin/cargo run --release > /tmp/opencode/u1-render.ppm'` exits 0, and the
  output starts `P3`, `200 100`, `255` and holds 20003 lines.
- `git -C /home/opc/projects/toy-raytracer-runs/run007/serial diff --check` passes.
- The product worktree has no change at `d4648c7`, where base equals head. The four edited files
  belong to the workspace root repository, which the workflow plugin commits. No test function is
  added or deleted.

**Guarantees later work relies on:**
- A rerun of `/user-test` can execute every story command through `tester_cli`, because each quoted
  command matches an allowlist entry and resolves in `/bin/sh`.
- The rendered-image, slow and conditional gates do not apply to this phase, because no render loop,
  material, camera, output format or product behavior changes.
- The plan orchestrator marks the plan's `UT` row done once this evidence stands. No further phase
  document follows.
