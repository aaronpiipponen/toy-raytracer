# Documentation pass for the release

- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate), owner plan-a - the fallback sentence
  "Until the command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead." is
  false once the command-line phase is in the integration branch and every active worktree has
  merged it. Resolve it at the last release, when no active worktree's binary lacks the command
  line. Replace that sentence with the PPM command through the real interface
  (`cargo run --release -- --format ppm --output /tmp/opencode/render.ppm`), and keep the PNG
  command above it as it stands.
- `src/vec3.rs:21` - the comment on `cross` says "For the triangle normals the geometry plan adds."
  A permanent code comment must never mention a plan or phase. Not fixed in the materials plan
  because the geometry plan owns that file's use of `cross`; the release clears it after both plans
  land.
