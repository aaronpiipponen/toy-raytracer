# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Usage:** `docs/usage.md` - how to build, run and configure a render.
- **Rendering model:** `docs/rendering.md` - how a frame is produced, with its diagram in `docs/diagrams/`.
- **Code architecture:** `docs/architecture.md` - the modules, data flow, extension points and tests.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `vec3.rs`, `ray.rs`, `camera.rs`, `hittable.rs` (hit record, the `Hittable` trait, the scene list), `aabb.rs` (axis-aligned bounding boxes), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `sphere.rs`, `plane.rs`, `triangle.rs`, `png.rs` (the PNG writer), `rng.rs` (seeded randomness).

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `README.md`, `docs/requirements.md`, `docs/usage.md`, `docs/rendering.md` and `docs/architecture.md`; diagrams in `docs/diagrams/`, images and the logo in `docs/assets/`.
