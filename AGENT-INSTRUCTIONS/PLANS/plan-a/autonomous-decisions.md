# Autonomous decisions

## 2026-12-06 - Detail A2 against the current outward normal without a coordinator settlement

- **Decision:** A2 (glass) is detailed against the outward normal the hit record carries today,
  using the ray direction to tell entering from leaving, with no face flag. The plan text that
  required a coordinator settlement with the geometry plan was corrected to say the geometry plan's
  later face-side change is outside this plan.
- **Reason:** This run is serial with no other plan running beside it, as the user stated, so there
  is no coordinator partner to settle with. The plan's own binding design rule already fixed the
  glass shape: outward normal plus ray direction, no face flag of its own. This is an internal
  representation choice; the rendered glass behaviour still meets requirements 4 and 6.
- **Undo:** revert the coordinator wording in `full-plan.md` and `done/A1-diffuse-and-metal-materials.md`
  and re-block A2 until a geometry plan exists to settle the shared face-side shape with.
