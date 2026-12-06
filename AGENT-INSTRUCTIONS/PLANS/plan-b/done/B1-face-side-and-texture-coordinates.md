## Phase B1 - Face side and texture coordinates

**Status:** done.
**Depends on:** none.
**Gate level:** standard.

**Frozen contract:**
- `HitRecord` carries `t`, `point`, `normal`, `front_face`, `u` and `v`. `normal` always points
  against the ray.
- `HitRecord::new` is the only constructor of a record. It takes the ray, `t`, the point, the
  outward normal and `(u, v)`, and decides `front_face` from the sign of the ray direction against
  the outward normal. Shapes call it rather than build a record literal.
- `Sphere::hit` computes `(u, v)` from the outward normal's latitude and longitude, so a front-face
  and a back-face hit of the same surface point get the same texture coordinates.
- `Hittable`, `HittableList` and `src/main.rs` are unchanged. The normal colouring keeps receiving a
  ray-facing normal, and the rendered image stays byte-identical.

**Decisions later phases rely on:**
- Shapes hand `HitRecord::new` their outward normal and their own `(u, v)`. Later geometry supplies
  planes' and triangles' coordinates the same way.
- `(u, v)` is not clamped, wrapped or normalised outside the shape's own formula. Each shape owns
  its mapping into `0..=1`.

**Verification that proved it:** `cargo build`, `cargo test`, `cargo clippy -- -D warnings`,
`cargo fmt --check` and `git diff --check` passed. The PPM rendered at the base commit and at the
tested head compare identical. Tests added: a back-face hit and a sphere texture-coordinate hit.
One existing sphere test gained a `front_face` assertion.

**Carry-over into B2 (no new tests):**
- `src/vec3.rs` - delete the `// For the triangle normals the geometry plan adds.` comment and the
  `#[allow(dead_code)]` on `cross`, because the triangle uses `cross`.
- `src/main.rs` - reword the `mod rng` comment `// Seeded randomness for the scattering and sampling
  the plans add.` into a present-tense statement that names no plan.
