# Documentation deferred to the release

Items explicitly deferred to the release instead of being done in a phase. The release resolves
each one and deletes its entry here.

- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate) - the fallback sentence "Until the
  command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead." is
  unnecessary once the output plan's command line is merged into the integration branch. That
  sentence is the only PPM example in the file, so the release replaces it with the real PPM
  command `cargo run --release -- --format ppm --output /tmp/opencode/render.ppm` and keeps the
  existing PNG command. Deferred 2026-11-24: the file is shared by every worktree, and the sentence
  is still true in worktrees whose binary has no command line yet.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` (repository map) - the `src/` map does not mention `png.rs`,
  which this plan added. The file is shared by every worktree, so the release adds `png.rs` to the
  map after the merge; the map's other listed modules belong to the geometry and materials plans and
  are theirs to confirm.
