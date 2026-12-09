## Phase R2 - User-test command path

**Status:** done.
**Depends on:** C1 and C3 (the tester runs their command line).

**Frozen contract later phases depend on:**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` holds exactly these three entries, in this order:
  `/home/opc/.cargo/bin/cargo test`, `/home/opc/.cargo/bin/cargo build` and
  `/home/opc/.cargo/bin/cargo run --release`. `max_pairs`, `min_free_gib`, `settle_ms`, `locks`,
  `cli_timeout_ms` and `_comment` keep their values; the file is valid JSON.
- The six user-story files (`check-the-program/run-the-automated-checks/{A,B}.md`,
  `start-the-program/build-the-program/{A,B}.md` and
  `start-the-program/run-the-default-render/{A,B}.md`) name exactly those three absolute command
  strings and no bare `cargo build`, `cargo test` or `cargo run --release`. A command in a story
  matches one seed entry exactly, because the tester can run only the seed strings.
- The absolute path `/home/opc/.cargo/bin/cargo` is a rustup proxy that resolves the toolchain in a
  shell without `~/.cargo/bin` on `PATH`; it is the expanded form of the `~/.cargo/bin/cargo` note in
  `AGENT-INSTRUCTIONS/LOCAL/gates.md`, spelled out because `/bin/sh` does not expand `~`.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/user-stories/report.md` and the per-story `report-A.md` and
  `report-B.md` keep their recorded bare commands and their `candidate` statuses; they record the
  completed test run and are not edited. The approved P1, P2 and P3 problems are closed by the
  command path above, not by a report edit.
- No product code, `Cargo.toml`, `src/`, `tests/`, `README.md`, `docs/` or output bytes changed, and
  no test function was added or deleted. There is no wrapper script, PATH export, alias, shell
  function, fallback or second command path, and no fourth command.

**Exit:** the tester's shell runs build, test and the default render through
`/home/opc/.cargo/bin/cargo`, the seed and the six stories name the same three strings, and P1, P2
and P3 are closed.
