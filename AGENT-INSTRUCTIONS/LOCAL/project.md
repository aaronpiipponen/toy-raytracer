# Project sources of truth

- **Product overview:** `README.md` - a small dependency-free Rust raytracer that renders one fixed scene.
- **Requirements:** `docs/requirements.md` - what the finished program does; the section a change touches is required reading.
- **Repository map:** `src/` - `main.rs` (scene, render loop, output, command line), `vec3.rs`, `ray.rs`, `camera.rs`, `hittable.rs` (hit record, the `Hittable` trait, the scene list), `sphere.rs`, `plane.rs` (infinite planes), `triangle.rs` (triangles), `aabb.rs` (axis-aligned bounding boxes), `rng.rs` (seeded randomness), `material.rs` (the `Material` trait and the diffuse, metal and glass materials), `png.rs` (the PNG writer).

## Workflow slots

- Domain rules: `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`.
- Gates: `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Documentation: `README.md` and the pages in `docs/` (`requirements.md`, `running.md`, `rendering.md`, `geometry-and-materials.md`), the diagram in `docs/diagrams/`, and the logo in `docs/assets/brand/`. See `AGENT-INSTRUCTIONS/LOCAL/documentation-pages.md`.

The shared workflow instructions under `AGENT-INSTRUCTIONS/BUILDING`, `AGENT-INSTRUCTIONS/PLANNING`, `AGENT-INSTRUCTIONS/SUBAGENTS`, `AGENT-INSTRUCTIONS/TOOLS` and `AGENT-INSTRUCTIONS/PUBLISHING` are read-only inside toy runs, and the harness hard-denies edits to them. Record anything that seems wrong there in the plan findings or handoff for the harness owners instead of editing them.

Release sessions in toy runs never use the question tool (no user answers in a run; the driver brief's standing approval covers release gates). Before the archive move, load the `my-workflow` skill so the shell guard permits moving the plan folder.
