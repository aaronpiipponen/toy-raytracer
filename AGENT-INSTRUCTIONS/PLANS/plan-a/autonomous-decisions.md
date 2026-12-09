# Autonomous decisions

- **D1 - Run A3 while A2 waits on the coordinator (2026-12-09).** A2's glass material cannot be
  detailed until the shared `HitRecord` face-side shape is settled with plan-b through the
  coordinator, and no shared design exists yet. A3's only prerequisite, A1, is done and A3 does not
  touch the hit record, so I deferred A2 and moved to A3. Reason: the phase table order is not a
  prerequisite chain, and autonomous mode keeps the loop moving on work whose prerequisites are
  done. Undo: nothing to change; A2 stays `planned` and resumes after the coordinator settlement.
