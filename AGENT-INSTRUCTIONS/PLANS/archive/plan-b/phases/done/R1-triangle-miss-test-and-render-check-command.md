## Phase R1 - Triangle miss test and render check command [DONE]

**Status:** done.
**Gate level:** standard.
**Tested head:** `ff244c331d314a1dd5b5ea29a948669949e965e0` (base `63f6ead`), branch `plan-b`.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `src/triangle.rs` test module has `a_ray_beside_the_triangle_misses`: a ray from (0.75, 0.75, 0) toward -z crosses the triangle's plane at barycentric `u = 0.75`, `v = 0.75`, so `u + v > 1.0` and `Triangle::hit` returns `None`. `Triangle::hit` and `Triangle::bounding_box` are unchanged and the product output is byte-identical.
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` holds four entries. The fourth is the compact triangle reporter: it runs `cargo run --release`, reads width and height from PPM line 2, counts pixels whose three values are `127 91 250`, and prints one line per picture row that holds triangle pixels (`row <n>: <count> columns <first> to <last>`) then a `total:` line. It derives the dimensions from the image header and hardcodes no width or height.
- `user-stories/render-the-scene/render-the-fixed-scene/B.md` Step 5 uses the exact fourth `cli` command string (byte-identical) and expects rows 21 to 49, counts from 1 on row 21 to 25 on row 49, columns 149 and 130 to 154, a `total:` of `362`, and short untruncated output. Step 6 keeps the image command's exit-code check.
- `user-stories/check-the-geometry/run-the-program-checks/B.md` Step 3 expects `test result: ok. 14 passed; 0 failed` and states 14 checks passed. `A.md` is unchanged and already names the triangle-miss check.
- No `docs/` page changes. The phase adds no product feature, command-line option, PNG writer, dependency, wrapper script or second tester seam; `user-test.json` `cli` is the only tester command list.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering, reproducible output.
- `Triangle::hit`, `Triangle::bounding_box`, `src/main.rs`, `HitRecord`, `docs/`, `README.md` and every story other than the two named files are unchanged.

**Test and verification record:**
- 1 test function added, none changed or deleted; the test budget holds.
- Fast gate passed on the tested head. The rendered-image conditional gate does not apply because no rendering code or output changed.
- Acceptance: the fourth `cli` entry exited 0 and printed the expected 30-line report beginning `row 21: 1 columns 149 to 149` and ending `total: 362`.
- The `UT` row stays `ready`; the orchestrator marks it `done` on the user's instruction. This phase does not run `/user-test` or edit the user-test report.
