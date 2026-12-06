# Autonomous decisions - plan-b

Orchestrator-only record of decisions taken under the user's autonomous-mode authorization. Each is
small, inside the approved plan scope and easily undone.

1. **A2r ports the committed B1 record contract onto plan-a instead of leaving the glass rewrite to
   the release.** Reason: plan-a holds the material type and plan-b holds the face side; porting the
   face side where the material lives makes both branches use the agreed convention, so glass is
   written and tested against the merged record now and the release only resolves text. Undo: drop
   A2r's port, let A2 target the outward-normal record, and add the glass adaptation to the release
   merge.
2. **The scene triangle added by plan-b gets a Lambertian material with albedo
   `Colour::new(0.2, 0.7, 0.3)` at the release merge.** Reason: every object must have a material;
   a green triangle is clearly visible and distinct from the red-brown centre sphere, the grey
   ground and the metal sphere. Undo: change the one colour in the merged `scene()`.
3. **Field order and constructor order put `material` last** (`t, point, normal, front_face, u, v,
   material`; `new(ray, t, point, outward_normal, u, v, material)`). Reason: B1's landed order is
   fixed, so the material is appended rather than slurred into the middle. Undo: reorder the field
   and the arguments in one place and update the call sites.
