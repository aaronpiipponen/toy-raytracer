# Autonomous decisions

Orchestrator-only record. Children never read or edit this file.

## 2026-11-24 - Either output extension or explicit format

- **Decision:** an explicit `--format` wins over the output file's extension; an extension that is
  neither `.png` nor `.ppm` (with no explicit format) is a bad value, so it prints the usage line and
  exits non-zero.
- **Reason:** requirement 12 names both an explicit option and an extension-derived default without
  saying which wins; the flag the user typed is the more specific statement of intent, and failing on
  an unknown extension keeps one format choice instead of guessing.
- **Undo:** state the precedence in `docs/requirements.md` item 12 and re-detail C1; the change is one
  branch in the option resolver.

## 2026-12-08 - User-test commands follow the file output

- **Decision:** replaced the seed user-test command that parsed PPM from standard output with the
  file-based commands: explicit `--output ...png` plus `file ...png`, and explicit `--format ppm
  --output ...ppm` plus `sed -n '1,2p' ...ppm`. Also added the commands the suite needs for the
  defaults story and the bad-option story: a default-size render to `...defaults.png` plus `file` on
  it, and three rejected invocations (`--bogus`, `--format jpeg`, `--samples 0`). `cargo test`,
  `cargo build` and no locks stay.
- **Reason:** the old command parses the pre-plan PPM-on-stdout image. This plan deliberately removed
  image bytes from standard output, so the old command now yields nothing and cannot check the
  product; the new commands check the output and the failure behavior the requirements describe.
- **Undo:** restore the previous `cli` array in `AGENT-INSTRUCTIONS/LOCAL/user-test.json`; nothing in
  the product changed.
