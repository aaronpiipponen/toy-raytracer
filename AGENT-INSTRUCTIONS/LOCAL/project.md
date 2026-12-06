# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Documentation pages:** `docs/command-line.md` (user), `docs/rendering.md` (technical) and `docs/architecture.md` (developer) - the program as it is, with diagrams in `docs/assets/diagrams/` and the logo in `docs/assets/brand/`.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `png.rs` (the PNG writer), `vec3.rs`, `ray.rs`, `camera.rs`, `hittable.rs` (hit record, the `Hittable` trait, the scene list), `aabb.rs` (an axis-aligned bounding box), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `plane.rs` (an infinite plane), `triangle.rs` (a triangle), `sphere.rs`, `rng.rs` (seeded randomness).

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `README.md`, `docs/requirements.md` and the pages under `docs/`, with diagrams in
  `docs/assets/diagrams/` and the logo in `docs/assets/brand/`.
