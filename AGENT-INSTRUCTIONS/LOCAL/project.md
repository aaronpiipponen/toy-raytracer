# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Repository map:** `src/` - `main.rs` (scene, render loop, command line, output), `vec3.rs`, `ray.rs`, `camera.rs`, `hittable.rs` (hit record, the `Hittable` trait, the scene list), `aabb.rs` (axis-aligned bounding boxes), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `sphere.rs`, `plane.rs` (infinite planes), `triangle.rs` (triangles), `png.rs` (PNG writer), `rng.rs` (seeded randomness).
- **Documentation:** `docs/` - `requirements.md` (what the program does), `usage.md`, `rendering.md`, `geometry.md`, `image-formats.md` and `development.md`; the page set and glossary are in `AGENT-INSTRUCTIONS/LOCAL/documentation-pages.md`.

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `AGENT-INSTRUCTIONS/LOCAL/documentation-pages.md`.
