# Autonomous decisions

## 2026-12-08 - Shared hit-record shape with the geometry plan

- **Decision:** A2 carries this branch's half of the shared hit-record shape from
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: `HitRecord` gains `front_face`, `Sphere::hit`
  makes `normal` face the ray and records the face side from its outward normal, and `Dielectric`
  reads `front_face`. Texture coordinates and the single `HitRecord::new` constructor stay with the
  geometry plan.
- **Reason:** A2 must keep working after the release merges the geometry plan's B1, which replaces
  the outward normal with a ray-facing one (requirements item 7). Without a face side on this branch,
  glass could not tell entering from leaving. No coordinator runs this pair, and the target shape is
  fully determined by the requirement and B1's detailed phase.
- **Undo:** drop the `front_face` field and its computation and let glass derive the face side from
  the outward normal again. The rendered image is unchanged either way, because every hit in the
  current scene is a front-face hit.
