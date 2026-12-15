# Documentation pass for the release

- `src/vec3.rs:21` - the comment on `cross` says "For the triangle normals the geometry plan adds."
  A permanent code comment must never mention a plan or phase. Not fixed in the materials plan
  because the geometry plan owns that file's use of `cross`; the release clears it after both plans
  land.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate) - the fallback sentence "Until the
  command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead." is
  unnecessary once the command line is in the integration branch; delete it then and keep the PNG
  command and the PPM command. Owner: plan-a release. Handed over from plan-c at its archive:
  the file is shared by every worktree, and the sentence is true in a worktree whose binary has no
  command line yet. Delete it at the plan-a release merge, when the merged tree carries the
  command line.
