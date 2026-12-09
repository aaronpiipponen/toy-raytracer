# Documentation pass for the release

- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate) - handed off from plan-c when it
  released first on 2026-12-09. The fallback sentence "Until the command-line phase lands,
  `cargo run --release > /tmp/opencode/render.ppm` instead." is stale once this plan's release has
  synced `main`, because the output plan's command line is then in every worktree that runs the
  gate. Delete that sentence; the PNG command above it stays. There is no separate PPM command in
  the gate today, so if the release wants the gate to keep exercising PPM, add
  `cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/render.ppm`
  rather than the stdout form. Owner: plan-a release.
- `src/vec3.rs:21` - the comment on `cross` says "For the triangle normals the geometry plan adds."
  A permanent code comment must never mention a plan or phase. Not fixed in the materials plan
  because the geometry plan owns that file's use of `cross`; the release clears it after both plans
  land.
