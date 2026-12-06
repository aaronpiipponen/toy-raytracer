# Documentation pass for the release

Items deferred to the documentation hotfix after the last release. Each names the file and what is
wrong.

- `docs/requirements.md` item 10 (lines 29 to 30), owner documentation hotfix - says "Every object
  reports an axis-aligned bounding box" and then "An infinite plane has no box". The implementation
  reports `Option<Aabb>`, with the plane and the scene list returning `None`. Tighten the wording
  only if the user agrees, because this requirement is user owned. Moved from plan-b.
- `README.md` line 5, owner documentation hotfix - the code fence is tagged `sh`, which is not in
  the style guide's illustrative language list. Cosmetic. Moved from plan-b.
