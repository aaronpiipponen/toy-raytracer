# Autonomous decisions

Decisions the plan-b orchestrator settled inside the user-approved scope during autonomous mode.
Each is small, easily undoable and behavior-neutral beyond restoring the user's stated intent.

## 2026-12-08 - Triangle material colour in the merged scene

- **Decision:** the triangle that plan-b adds gets a diffuse material with albedo `(0.2, 0.4, 0.8)`
  in the scene that the release composes from plan-a's materials and plan-b's geometry.
- **Reason:** after materials land, every object needs a material (requirements item 1), and neither
  plan branch can supply the triangle's material alone. A distinct blue keeps the triangle readable
  against the red-brown centre sphere and the grey metal sphere.
- **Undo:** change the one `Lambertian::new(Colour::new(0.2, 0.4, 0.8))` literal in `scene()`.
