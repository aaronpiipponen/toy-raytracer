## Phase Z1 - Closing survey and user acceptance [DONE]

Implemented and verified. The plan's closing survey ran at head `afdc56b` on 2026-12-08: four
independent read-only area scouts, then one independent cross-check of every claim (16 confirmed, 0
rejected). The note is `findings/closing-survey-2026-12-08.md`. No product file changed.

**Frozen contract / result:**

- The rendered scene meets requirements 1 to 6: matte, metal and glass spheres, a 50-bounce limit with
  black at the limit, gamma 2 output, 16 jittered samples by default, and one seeded generator.
- The plan is not closed or archived; the release closes it after the user-test phase.
- Accepted by the user on 2026-12-08. Accepted as-is: the two minor test gaps (metal fuzz coverage,
  straight-on glass branch) stay unfixed by decision; they are noted in the survey.
- Release deferrals live in `docs-pass.md`: the `src/vec3.rs:21` plan-referencing comment, the
  `src/hittable.rs:23` imprecise doc wording, and the command-line claim in
  `AGENT-INSTRUCTIONS/LOCAL/project.md:5` and `repo-rules-domain.md:5`.
- Requirements 7 to 10 (face sides, texture coordinates, planes and triangles, bounding boxes) remain
  the geometry plan's scope.
