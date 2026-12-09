# Survey cross-check (2026-12-09)

One independent read-only `ops-scout` cross-checked every area claim with evidence. No build or
test was rerun; source and git are authoritative.

## Per-claim verdicts

| # | Claim | Verdict |
|---|---|---|
| 1 | PNG writer correct; no findings | CONFIRMED. `src/png.rs:15-90`, `tests/cli.rs:165-260`, `src/main.rs:203-204`; `write_ppm` unique at `src/main.rs:96,204`; no dep/unsafe/compression. |
| 2 | Render/progress correct; no findings | CONFIRMED. `src/main.rs:72-87,193-206,230-241`; stdout writes only `eprintln!` errors. |
| 3 | CLI/settings correct; findings (a)-(d) | CONFIRMED. Five options one `Settings` (`src/main.rs:116-147`); bounds; last wins; explicit format wins; error paths exit 2/1; exactly three binary tests (`tests/cli.rs:40,88,109`). (a) fact right, Low test gap; (b)(c)(d) Info right. |
| 4 | Docs/invariants overall | CONFIRMED, but (e) severity OVERSTATED: `allow(dead_code)` sites pre-exist at base `e1293ef` and plan-c worsened none; treat as Info/out of scope. |

## Finding-level judgments

- (e) `allow(dead_code)` - fact confirmed (`src/main.rs:8`, `src/hittable.rs:11`, `src/vec3.rs:22`,
  unchanged from `e1293ef`); severity overstated; out of plan-c scope.
- (f) C1 vs `gates.md` - CONFIRMED. `full-plan.md:110,124-125,140` contradict binding rule 8
  (`:65-68`). Real plan-state contradiction.
- (g) `docs-pass.md` PPM wording - CONFIRMED. `docs-pass.md:6-9` tells the release to keep a PPM
  command that does not exist apart from the fallback being deleted.

## Explicit answers

- (i) The C1 section is still fully present (`full-plan.md:91-152`), not a pointer to the done stub.
  Genuine plan-state problem per `PLAN-AUTHORING-SCOPING.md` §3f; **C3 has the same problem**
  (`:154-188`).
- (ii) The `docs-pass.md` deferral does not correctly describe the release action.
- (iii) Finding (a) is a test-coverage gap, not a user-visible defect; the binary prints the usage
  line.
- (iv) No `allow(dead_code)` site was created or worsened by plan-c.

## Missed items

1. C3 is also uncompressed in `full-plan.md` (`:154-188`); compress both C1 and C3.
2. The PNG multi-block path is untested: `tests/cli.rs:44-53` uses 8x4 (100 raw bytes), so only the
   single final block runs; the non-final `0x00` path (`src/png.rs:27-33`) runs only when raw
   > 65535. Code looks correct; branch has no test coverage.
3. Done stubs duplicate exact signatures/config, against `PLANS/README.md:30-32`; the C1 stub's
   `render(width, height, samples)` is superseded by C3.
4. Test CRC/Adler helpers are copied from the writer (`tests/cli.rs:283-306` vs `src/png.rs:66-90`);
   the independent "PNG opens" check is the real guard.
5. Minor CLI coverage gaps: width/height lower bound 2, unknown `--format` value, explicit `png`
   over a `.jpg` path are not test-asserted.

## Overall verdict

Product code is sound against requirements 11-13; no WRONG statement in the area returns and no
code defect. The real closing-survey work is plan/documentation hygiene: compress the C1 and C3
sections in `full-plan.md`, resolve the C1-vs-`gates.md` contradiction, correct `docs-pass.md`'s PPM
wording, and trim duplicated signatures from the done stubs. Treat `allow(dead_code)` as
pre-existing base scaffolding.
