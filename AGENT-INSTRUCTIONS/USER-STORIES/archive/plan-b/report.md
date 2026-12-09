# User test: plan-b

## Coverage
| Story | A | B |
|---|---|---|
| check-the-geometry/run-the-program-checks | pass | pass |
| render-the-scene/render-the-fixed-scene | pass | fail |

## Problems

### P1 The suite has no ray-misses-a-triangle check
- Story: check-the-geometry/run-the-program-checks (A)
- Steps: Run `~/.cargo/bin/cargo test` and read the full test list.
- Expected: A "ray that misses a triangle" check, in addition to the triangle texture-coordinate check.
- Actual: The suite has 13 tests and no triangle-miss test. The only triangle test is `a_ray_hits_the_triangle_with_barycentric_coordinates`, which covers a hit, not a miss, so triangle miss behaviour is untested.
- Kind: non-interactive
- Status: candidate

### P2 Truncated output prevents verifying the triangle in the render
- Story: render-the-scene/render-the-fixed-scene (B)
- Steps: Run `~/.cargo/bin/cargo run --release` and inspect the output returned by the CLI tool.
- Expected: The full 200x100 pixel body, including the triangle block around rows ~20–50, columns ~130–155, expecting `127 91 250` forming an upright triangle.
- Actual: The returned output stops after roughly the first 2–3 pixel rows, far above the triangle's expected rows, so no `127 91 250` lines or triangle block are visible and the step cannot be judged. Report A hit the same truncation and could not inspect the ground, centre sphere or triangle either. The program exited 0 and produced well-formed data up to the cut; this is a tool output-capture limitation, not a program failure.
- Kind: non-interactive
- Status: candidate
