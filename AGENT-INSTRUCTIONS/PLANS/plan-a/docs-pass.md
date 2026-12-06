# Documentation pass for the release

- `AGENT-INSTRUCTIONS/LOCAL/gates.md` (rendered-image gate), owner plan-a - the fallback sentence
  "Until the command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead." is
  false once the command-line phase is in the integration branch and every active worktree has
  merged it. Resolve it at the last release, when no active worktree's binary lacks the command
  line. Replace that sentence with the PPM command through the real interface
  (`cargo run --release -- --format ppm --output /tmp/opencode/render.ppm`), and keep the PNG
  command above it as it stands. Until then, the first command exits 0 without writing a file on a
  worktree that lacks the command line; the fallback is the correct interim command.
- `README.md:6` - `cargo run > image.ppm` is correct on the interim branch but becomes wrong once
  the output plan's file output and command line land. Update the command to the final interface
  when the release merges the output plan.
- `src/vec3.rs:21` - the comment on `cross` says "For the triangle normals the geometry plan adds."
  A permanent code comment must never mention a plan or phase. Not fixed in the materials plan
  because the geometry plan owns that file's use of `cross`; the release clears it after both plans
  land.
- `docs/requirements.md` item 10 (lines 29 to 30), owner documentation hotfix - says "Every object
  reports an axis-aligned bounding box" and then "An infinite plane has no box". The implementation
  reports `Option<Aabb>`, with the plane and the scene list returning `None`. Tighten the wording
  only if the user agrees, because this requirement is user owned. Moved from plan-b: the
  documentation hotfix owns it after the last release.
- `README.md` line 5, owner documentation hotfix - the code fence is tagged `sh`, which is not in
  the style guide's illustrative language list. Cosmetic. Moved from plan-b: the documentation
  hotfix owns it after the last release.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` line 5, owner plan-a - the repository map describes the
  materials module as the trait plus diffuse and metal, but the merged product adds the glass
  `Dielectric`. Update when plan-a's release merge brings its materials onto the integration
  branch. Moved from plan-b.
