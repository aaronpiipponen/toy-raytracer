## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Depends on:** B1 (done), B2 (done), B3 (done).
**Gate level:** minimal.

**Frozen contract:**
- The closing survey covers the whole area plan-b added or changed, not a diff: the hit record's
  face side and `(u, v)`, planes and triangles, and bounding boxes, checked against
  `docs/requirements.md` items 7 to 10. Nothing is fixed in this phase.
- Method: four independent read-only area surveys, then one independent claim-by-claim cross-check
  against the files. The dated note `findings/closing-survey-2026-12-06.md` holds the method, every
  finding with `file:line` evidence, the user-review list, the rendered image and the acceptance.
  It records 56 claims: 50 confirmed, 5 rejected at citation level with the substance surviving,
  and 1 uncertain with its conclusion surviving.
- Requirements 7 to 10 hold in the code at tested revision `c666275` on branch `plan-b` with a
  clean worktree: `HitRecord::new` sets `front_face` and the ray-facing normal for every shape,
  every shape supplies `(u, v)` in `0..=1`, `Plane` and `Triangle` exist as one module each and
  enter the scene as `Box<dyn Hittable>`, and `HittableList` tests a shape's box before the shape
  while always testing a `None` box. No code defect was found.
- No duplicate intersection path, second record constructor, redundant check, stored receipt or
  test bloat was found. The 13 test functions grew 5 to 7 to 10 to 13, each phase at or under the
  per-phase cap.
- No product code, test, dependency, configuration or permanent documentation changed in this
  phase. The only writes are the survey note, the deferred-items list and this contract.
- Rendered image: `/tmp/opencode/render-z1-final.ppm`, 200 by 100, rendered once from the tested
  revision. It is byte-identical to the B3 baseline `/tmp/opencode/render-b3-before.ppm` and shows
  the sky gradient, both normal-coloured spheres and the upper-right triangle.
- Acceptance: the user accepted the survey findings and the rendered image on 2026-12-06, as
  recorded in the note's `Acceptance` section.

**Decisions later phases rely on:**
- The survey findings are documentation-level and none is repaired in plan-b. The three
  `src/hittable.rs` wording nits (`:45`, `:48-49`, `:53`), the shared
  `AGENT-INSTRUCTIONS/LOCAL/project.md:5` target map and the optional `docs/requirements.md:25-27`
  tightening are recorded in `docs-pass.md` and belong to the release's documentation pass.
- The unused `Aabb` derives and the trait-required `HittableList::bounding_box` returning `None`
  stay as they are.
- Plan closure and archiving belong to the release after the user's explicit authorization. This
  phase never archives the plan.

**Verification that proved it:** the documentation-only gate for the note: the note was reread
against the saved returns, its paths and `file:line` citations were checked, and
`git status --porcelain` is empty at `c666275`. The single survey render matched the B3 baseline
under `cmp`. No fast gate, test, clippy, fmt or other verification was rerun, because B3's receipt
already proves the unchanged revision. Test functions added: 0.
