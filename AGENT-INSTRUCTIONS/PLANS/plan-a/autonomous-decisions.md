# Autonomous decisions

Only small, easily undoable, behavior-neutral choices inside the approved scope. Product decisions
belong to the user.

## 2026-12-08 - the seeded generator advances per sample, not per pixel

- **Decision.** In the merged render seam settled with plan-c (pair `plan-a-A2+plan-c-C3`), one
  `Rng::new(SEED)` is created per render and every traced ray draws from that one stream in
  row-major order, so the generator advances per sample.
- **Why.** It is the shape the plan's samples phase (A3) already requires ("each pixel averages that
  many rays ... sharing one seeded generator"), and per-pixel reseeding would make averaging
  pointless once scattering lands. Both plans' requirements say all randomness comes from the one
  seeded generator (requirement 6).
- **Reversible.** Change the loop to draw one ray per pixel and reuse it across samples; no data or
  contract depends on it. Recorded in `PLANS/shared/plan-a-A2+plan-c-C3.md`.

## 2026-12-08 - run the samples phase before glass

- **Decision.** After the pair settlement, implement the samples phase (A2r) before A2 (glass).
- **Why.** A2 is blocked on the plan-b hit-record shape, which must be settled before A2 is detailed;
  A2r is independent of that shape and its prerequisites (A1 and the settled render seam) are done.
- **Reversible.** Phase order only; A2 stays planned and follows unchanged. This is workflow
  sequencing, not a product behavior change.
