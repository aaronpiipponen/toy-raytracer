## Phase B3 - Bounding boxes

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `4563d10` on branch `plan-b` (base `db9e98f`).

**Frozen contract:**
- `src/aabb.rs` holds `Aabb { pub min: Vec3, pub max: Vec3 }`, `Aabb::new(min, max)` and
  `pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool`, a slab test over one
  `t_min..t_max` interval with no padding and no epsilon.
- `Hittable` in `src/hittable.rs` has two required methods with no default body:
  `hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>` and
  `bounding_box(&self) -> Option<Aabb>`.
- `Sphere::bounding_box` returns `Some(Aabb)` around `center - radius..center + radius`;
  `Triangle::bounding_box` returns the min/max box of its three vertices; `Plane::bounding_box` and
  `HittableList::bounding_box` return `None`.
- `HittableList::hit` computes the nearest limit once per object, skips an object when its box is
  `Some` and misses `t_min..limit`, and otherwise keeps the nearest record.
- `src/main.rs` declares `mod aabb;`. `HitRecord`, `HitRecord::new`, `Hittable::hit`, `ray_colour`,
  `render`, `write_ppm`, `scene()` and the three shapes' `hit` bodies are untouched; the fixed scene
  keeps two spheres and one triangle.
- The rendered PPM is byte-identical to the `db9e98f` render, and the two `src/main.rs` tests pass
  with no edit.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` names `aabb.rs` (an axis-aligned bounding box and its ray
  test) in the repository map.
- Test budget: 3 test functions added (one box hit, one box miss, one list skip), 0 changed, 0
  deleted.
