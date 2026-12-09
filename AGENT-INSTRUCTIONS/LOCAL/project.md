# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Documentation:** `README.md` - the product overview and usage; `docs/rendering.md` - the renderer; `docs/command-line.md` - the options and output; `docs/architecture.md` - the module map and tests; assets in `docs/diagrams/` and `docs/assets/`.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `vec3.rs`, `ray.rs`, `camera.rs`, `aabb.rs` (axis-aligned bounding boxes), `hittable.rs` (hit record, the `Hittable` trait, the scene list), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `sphere.rs`, `plane.rs`, `triangle.rs`, `png.rs` (the PNG writer), `rng.rs` (seeded randomness).

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `README.md`, `docs/requirements.md`, `docs/rendering.md`, `docs/command-line.md`, `docs/architecture.md`; assets in `docs/diagrams/` and `docs/assets/`.
