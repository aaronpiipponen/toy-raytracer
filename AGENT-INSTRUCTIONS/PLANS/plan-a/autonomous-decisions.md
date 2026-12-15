# Autonomous decisions

- Pair plan-a-A2+plan-b-B2 settlement: agreed to plan-b's shared HitRecord shape
  (`front_face`, `u`/`v`, ray-facing `normal`, sole `HitRecord::new` constructor carrying the
  material on plan-a). Reason: requirements item 7 already mandates ray-facing normal plus
  front_face, and Dielectric can derive entering/leaving and the refraction frame from those
  without storing an outward normal separately; Lambertian/Metal keep using `hit.normal`.
  Undo: renegotiate through the pair channel before resolution phases are detailed/implemented.
