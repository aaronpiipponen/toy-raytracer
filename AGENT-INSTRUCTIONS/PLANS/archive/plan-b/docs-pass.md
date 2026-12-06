# Documentation pass - deferred items

Items the plan deliberately leaves for the release's documentation pass, with the file and what is
wrong. None was changed in plan-b.

- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map names `material.rs` and a `main.rs`
  command line that are not in the current tree; they arrive with the materials and output plans.
  Reconcile the map after those land.
- `docs/requirements.md:25-27` - a plane's coordinates are described as the "hit point's position",
  while the code measures the offset from the plane's stored `point` (`src/plane.rs:43-45`), as the
  frozen B2 contract chose. Optionally tighten the wording.
