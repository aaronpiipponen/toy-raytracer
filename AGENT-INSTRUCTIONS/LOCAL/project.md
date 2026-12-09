# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `vec3.rs`, `ray.rs`, `camera.rs`, `hittable.rs` (hit record, the `Hittable` trait, the scene list), `aabb.rs` (axis-aligned bounding boxes), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `sphere.rs`, `plane.rs` (infinite planes), `triangle.rs` (triangles), `png.rs` (the PNG writer and its checksums), `rng.rs` (seeded randomness); `tests/cli.rs` drives the binary.
- **Documentation set:** `README.md` and `docs/` - the pages are listed in `AGENT-INSTRUCTIONS/LOCAL/documentation-pages.md`.

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `AGENT-INSTRUCTIONS/LOCAL/documentation-pages.md`.
