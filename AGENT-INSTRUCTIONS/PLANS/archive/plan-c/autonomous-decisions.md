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

## 2026-12-09 - C3 gate level raised to standard

- **Decision:** C3 (progress line) is verified at gate level `standard`, not the scoped `minimal`.
- **Reason:** the phase changes the render loop's signature and adds runtime output on standard
  error, so the fast gate plus the rendered-image check and a byte comparison are proportional; it
  still adds no test function and no durable record.
- **Undo:** lower the row to `minimal` and drop the byte comparison from the acceptance steps if the
  extra checks ever prove unnecessary; no code change depends on the level.

## 2026-12-09 - Survey accepted; plan-doc hygiene fixed without a remediation phase

- **Decision:** accept the closing survey under the session's standing approval, and fix the
  plan-documentation findings (compressed C1/C3 sections in `full-plan.md`, corrected the
  `gates.md` deferral wording in `docs-pass.md`, trimmed duplicated signatures from the two done
  stubs) directly rather than opening a remediation phase.
- **Reason:** the cross-check found no code defect; the remaining findings were plan/documentation
  hygiene only, which the cleanup skill lets the orchestrator make and then end the loop. The user
  pre-approved suggestions and asked for autonomous work, and the release remains the user's step.
- **Undo:** re-expand the C1/C3 sections and restore the deferral wording from the git history of the
  workspace root if a later reader needs the long form; no product behavior depends on it.
