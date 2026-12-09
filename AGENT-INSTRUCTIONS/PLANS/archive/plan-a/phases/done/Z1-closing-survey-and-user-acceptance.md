## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Frozen survey result for the release and the user-test phase.** Current source owns the exact behavior and line numbers; the dated survey note owns the evidence.

### Survey result
- One read-only survey covered the whole change set this plan owns on branch `plan-a` at revision `1c005e7e59d3c0250ad567265ace8e98b8b0fc23`: `src/material.rs`, the material-carrying hit record and the sphere seam, the bounce loop, gamma, sampling, the scene and `src/rng.rs`, the tests and the permanent docs.
- Four area scouts ran in parallel and one independent cross-check re-opened every citation: all 54 claims are CONFIRMED, with no defect and no drift from the user's decisions.
- Requirements 1 to 6 and 14 hold with `file:line` evidence in `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-2026-12-08.md`.
- The phase changed no product code, test, permanent doc or configuration; the worktree is clean at the surveyed revision.
- Render evidence: two release renders are byte-identical, the PPM header is `P3`, then `200 100`, then `255`, and the converted image shows the diffuse centre sphere, the diffuse ground, the metal sphere on the right and the glass sphere on the left with refracted sky and ground and a bright rim.

### Accepted decisions
- The four coverage gaps (bounce-limit black, metal fuzz blur, gamma-2 byte, nearest-hit selection) are consequences of the three-test-per-phase cap. The user accepted them and asked for no remediation phase; the metal fuzz blur is the strongest follow-up if one is ever wanted.
- The shared repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names modules and a command line that belong to the geometry and output plans. The user accepted this as other plans' work, to be confirmed at integration rather than fixed on this branch.
- The duplicated cosine between `Dielectric::scatter` and `refract` in `src/material.rs` is accepted as not worth a code change.
- The user accepted the survey findings and the rendered image on 2026-12-08. The note's `## User acceptance` section records it.

### Release consequences
- `AGENT-INSTRUCTIONS/PLANS/plan-a/docs-pass.md` holds the two deferred documentation items: the plan-naming `Vec3::cross` comment and the fallback sentence in the shared rendered-image gate.
- The branch-only `outward_normal` field gives way at the release to the geometry plan's `front_face`; the adaptation is in A2's frozen contract.
- The `UT` row stays `ready` for the user test. The release closes the plan after that test and any approved remediation.
