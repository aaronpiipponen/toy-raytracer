# Docs pass — deferred to release

- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` (repository map): add `plane.rs`, `triangle.rs` and
  `aabb.rs` with one-line descriptions. The existing `material.rs` entry becomes true only
  after the plan-a merge, so fix the line once at release when all modules exist.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate) - the fallback sentence "Until the
  command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead." is
  unnecessary once the command line is in the integration branch; delete it then and keep the PNG
  command and the PPM command. Owner: plan-b release. Handed over from plan-c at its archive:
  the file is shared by every worktree, and the sentence is true in a worktree whose binary has no
  command line yet. Delete it at the plan-b release merge, when the merged tree carries the
  command line. The plan-a release holds the same item; removing it at either release is enough,
  and the second release finds it gone.
