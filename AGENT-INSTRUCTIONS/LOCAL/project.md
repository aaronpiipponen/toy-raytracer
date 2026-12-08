# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `png.rs` (the PNG writer), `vec3.rs`, `ray.rs`, `camera.rs`, `aabb.rs` (an axis-aligned bounding box), `hittable.rs` (hit record, the `Hittable` trait, the scene list), `sphere.rs`, `plane.rs` (an infinite plane), `triangle.rs` (a triangle), `material.rs` (the `Material` trait and the diffuse and metal materials), `rng.rs` (seeded randomness).

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: none beyond `README.md` and `docs/requirements.md`.
