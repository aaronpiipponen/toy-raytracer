# Documentation deferred to the release

Items explicitly deferred to the release instead of being done in a phase. The release resolves
each one and deletes its entry here.

- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate) - the fallback sentence "Until the
  command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead." is stale once
  the output plan's command line is merged into the integration branch. Delete that sentence; the
  PNG command above it stays. There is no separate PPM command in the gate today, so if the release
  wants the gate to keep exercising PPM, add
  `cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/render.ppm`
  rather than keeping the stdout form. Deferred 2026-11-24: the file is shared by every worktree, and
  the sentence is still true in worktrees whose binary has no command line yet.
