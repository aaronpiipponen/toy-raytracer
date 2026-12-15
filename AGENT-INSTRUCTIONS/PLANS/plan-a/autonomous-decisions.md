# Autonomous decisions - plan-a

## 2026-12-16 - A2 proceeds without a coordinator settlement (serial run)

- Decision: detail and implement A2 (glass) against the outward normal `HitRecord` carries
  today, deciding entering/leaving inside `scatter` from that normal and the ray direction.
  The shared face-side shape with the geometry plan is reconciled at the release merge.
- Reason: the driver brief states no coordinator watches this serial run and no other plan
  runs beside this one, so the full-plan's "settled through the coordinator before A2 is
  detailed" step cannot occur. Domain invariant 4 requires completing each phase on its own
  branch in table order rather than deferring. A2 against today's normal is completable and
  matches requirement 4 and the plan's carry-over note.
- Undo: at the release merge, if the geometry plan's face-side change lands, adapt
  `Dielectric` to the shared shape (read the recorded front face) in a small reconciliation
  change; no scene or requirement change is involved.
