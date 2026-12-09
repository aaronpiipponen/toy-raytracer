## Phase R1 - User-test CLI environment

**Status:** done.
**Gate level:** minimal.

**Frozen contract (later work relies on this; current configuration owns the exact values):**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` is `["~/.cargo/bin/cargo test", "~/.cargo/bin/cargo build", "~/.cargo/bin/cargo run --release"]`. Every other key and the `_comment` text keep their content, and `cli_timeout_ms` stays `600000`.
- `~/.cargo/bin/cargo` is the toolchain path `AGENT-INSTRUCTIONS/LOCAL/gates.md` documents for a shell whose `PATH` has no cargo. The tester harness runs each `cli` string through `/bin/sh`, so the leading `~` resolves to the account home.
- Verified under `env -i HOME="$HOME" PATH=/usr/bin:/bin /bin/sh -c '...'` in the `plan-a` worktree `/home/opc/projects/toy-raytracer-runs/run008/serial/plan-a`: `cargo test` exits 0 with `test result: ok. 10 passed; 0 failed`, `cargo build` exits 0 with `Finished`, and `cargo run --release` exits 0 with `P3` as its first stdout line.
- No product code, test, story file, `user-stories/report.md` or other plan file changed. The only edit is the three `cli` strings.
- The `cli` array is the only seam for tester commands. There is no wrapper script, alias, shell profile edit, fallback command form or second command list.
- `/user-test` is not re-run by this phase. The orchestrator marks the UT row done on the user's instruction.

**Invariants:**
- Tester commands run in the plan worktree, which holds the Cargo project.
- A configured command that fails to resolve is reported as a failure.
- The repository's hard invariants are untouched: no dependency in `Cargo.toml`, seeded reproducible rendering, single-threaded, no `unsafe`.
