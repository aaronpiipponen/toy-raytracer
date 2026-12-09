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

## 2026-12-09 - Closing survey disposition

- **Decision:** no remediation phase is opened for the closing survey's low-severity findings. The
  unbounded numeric options, the non-UTF-8 argument panic, `--output -` as an ordinary filename and
  the 2-by-2 minimum are recorded as known limitations in `survey.md`, not fixed. The one
  documentation inaccuracy (the `docs-pass.md` wording about a nonexistent gates PPM command) is
  corrected directly in that file.
- **Reason:** requirements 11 to 14 are met and the fast and rendered-image gates are green; each
  remaining item is an uncommon or unsupported input that already fails loudly, and adding an upper
  bound would invent a policy value the requirements do not state. The test budget is full at three
  added functions, so the test-strength notes stay notes.
- **Undo:** open a remediation phase `P4` for any item the user wants tightened; each is a small,
  local change in `src/main.rs` (and a `docs-pass.md` deletion at release).
