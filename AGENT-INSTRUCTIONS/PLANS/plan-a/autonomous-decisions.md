# Autonomous decisions

- **D1 - Run A3 while A2 waits on the coordinator (2026-12-09).** A2's glass material cannot be
  detailed until the shared `HitRecord` face-side shape is settled with plan-b through the
  coordinator, and no shared design exists yet. A3's only prerequisite, A1, is done and A3 does not
  touch the hit record, so I deferred A2 and moved to A3. Reason: the phase table order is not a
  prerequisite chain, and autonomous mode keeps the loop moving on work whose prerequisites are
  done. Undo: nothing to change; A2 stays `planned` and resumes after the coordinator settlement.
- **D2 - Settle the A2 face-side shape from plan-b's landed B1 (2026-12-09).** The coordinator did
  not open a channel; the user approved continuing with my recommendation. plan-b's B1 is already
  implemented and authoritative, so the settlement is mechanically determined: the merged record
  carries plan-a's `material` plus B1's `normal` (against the ray), `front_face`, `u` and `v`, built
  through `HitRecord::new(ray, t, point, outward_normal, u, v, material)`. I wrote the shared design
  to `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`; A2 is detailed against plan-a's current
  outward normal and the release merge applies the `front_face` switch. Reason: implementation
  detail only, no product behaviour changes, and it unblocks the last implementation phase. Undo:
  delete that shared-design file and re-detail A2 if the coordinator settles a different shape
  before A2's code lands.
