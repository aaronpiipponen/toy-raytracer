## Phase Z1 - Closing survey and user acceptance [DONE]

Implemented and verified at head `8b6c026`. The survey round covered the whole branch
`e1293ef..8b6c026`. Build instructions retired. Later work consumes these frozen contracts:

- The closing survey note is `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-08.md`.
  It records the four surveyed areas, the single cross-check pass, every finding with `file:line`
  evidence, the out-of-scope observations and the user-review list. Nothing was fixed in the survey.
- The user accepted the survey and the rendered result on 2026-12-08. Requirements 11, 12 and 13 are
  met on this branch; the acceptance render produced an 80 by 40 PNG with an empty standard output
  and one `100%`-terminated standard-error line, and a 16 by 8 PPM with SHA-256
  `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`. The default 400 by 200 PNG was
  decoded independently (four stored blocks, valid chunk checksums and trailer).
- Accepted user-review outcome: the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` now names
  `png.rs`; `docs-pass.md` states the release deletes only the `gates.md` fallback sentence. The
  survey's test-coverage gaps and the test-side checksum duplication are accepted as they stand; the
  phase test budget stays spent (0 added, 0 changed, 0 deleted in Z1).
- Open findings carried to the release, not fixed here: the test coverage gaps (defaults, usage line
  and exit code 2, multi-block deflate) and the test-side checksum duplication. The release-side plan-c
  resolutions stay the centre-pixel test deletion and the gamma-2 wording on `to_byte`'s doc comment,
  as `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` records.
- The user-test phase `UT` is the next row and stays `ready`; it has no phase document, advancer or
  implementer.

**Held invariants:** no dependency in `Cargo.toml`, single-threaded rendering, no `unsafe`, seeded
and reproducible output, and no product code or test changed by the survey.
