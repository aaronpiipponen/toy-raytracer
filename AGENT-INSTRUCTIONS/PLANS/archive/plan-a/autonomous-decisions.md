# Autonomous decisions

- Pair plan-a-A2+plan-b-B2 settlement: agreed to plan-b's shared HitRecord shape
  (`front_face`, `u`/`v`, ray-facing `normal`, sole `HitRecord::new` constructor carrying the
  material on plan-a). Reason: requirements item 7 already mandates ray-facing normal plus
  front_face, and Dielectric can derive entering/leaving and the refraction frame from those
  without storing an outward normal separately; Lambertian/Metal keep using `hit.normal`.
  Undo: renegotiate through the pair channel before resolution phases are detailed/implemented.
- Pair plan-a-A3+plan-c-coding-done settlement: agreed to plan-c's proposal — adopt
  `render(width, height, samples)`, one seeded generator with pinned draw order (row-major
  pixels, per-sample jitter draws before scattering draws), plan-c's Settings/CLI and in-render
  row progress stay, shared `to_byte` keeps gamma 2, plan-a's scene/bounce `ray_colour` wins at
  merge. Reason: requirements 5 and 11-13 already specify jittered averaging, gamma 2, the CLI
  and progress; this keeps one `render`/`--samples`/default-16 seam. Undo: renegotiate through
  the pair channel before A3r/A3 are implemented.
