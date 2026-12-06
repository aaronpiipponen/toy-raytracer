# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Documentation:** `docs/` - `rendering.md` explains how the renderer produces an image, `modules.md` maps the source modules and where to change what, and `building.md` gives the build, run, option and test procedure. The root `README.md` is the product overview.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `vec3.rs`, `ray.rs`, `camera.rs`, `aabb.rs` (an axis-aligned bounding box and its ray test), `hittable.rs` (hit record, the `Hittable` trait, the scene list), `plane.rs` (an infinite plane, its hit and its in-plane texture coordinates), `triangle.rs` (three vertices, the Möller-Trumbore hit and barycentric texture coordinates), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `png.rs` (the PNG writer), `sphere.rs`, `rng.rs` (seeded randomness).

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `AGENT-INSTRUCTIONS/LOCAL/documentation-pages.md` names the page set, logo, diagram and screenshot.
