## Phase R1 - Metal fuzz coverage

**Status:** done.
**Frozen contract for the release.** Current source owns the exact names and values.

### Change
- `src/material.rs` gains one test, `a_metal_with_fuzz_bends_the_reflection_away_from_the_mirror_direction`, inside the existing test module after `a_metal_with_no_fuzz_reflects_about_the_normal`.
- The test builds a `Metal` with fuzz `0.3` and a ray travelling along `-z` onto a `+z` normal. It asserts the scattered direction stays on the normal side and sits `0.3` from the mirror direction, because the blur is the fuzz factor times a unit vector.
- No product code, other test, configuration or documentation changes.

### Gate
- The focused test passes, the fast gate stays green, and the rendered image is byte-identical before and after.
