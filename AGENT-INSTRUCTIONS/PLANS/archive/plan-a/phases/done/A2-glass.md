## Phase A2 - Glass

**Status:** done.
**Frozen contract for later phases and the release.** Current source owns the exact signatures, scene values and line numbers.

### Glass material
- `src/material.rs` holds `Dielectric { pub refraction_index: f64 }`, `Dielectric::new(refraction_index)` and its `Material` impl beside the diffuse and metal materials.
- The face side comes from `ray_in.direction.dot(hit.outward_normal) < 0.0`: entering divides the refraction index into 1.0, leaving uses the refraction index.
- The cosine is `(-unit_direction).dot(hit.normal)`, the sine follows from it, and total internal reflection is `refraction_ratio * sin_theta > 1.0`.
- A total-internal-reflection ray reflects and consumes no random value. Every other ray compares the Schlick reflectance with the next `next_f64` draw and reflects on a draw below it, refracting otherwise.
- Refraction, the cosine and the reflection use `hit.normal`, which faces against the ray. The private `refract` and `schlick` helpers sit beside `reflect`, and reflection reuses `reflect`.
- Glass never absorbs: it returns attenuation `(1.0, 1.0, 1.0)` with the scattered ray.
- The three glass tests cover Snell refraction at 30 degrees, total internal reflection at the critical angle and Schlick reflection at grazing incidence.

### Hit record
- `HitRecord` carries `pub outward_normal: Vec3` between `normal` and `material`. The field exists on this branch only to derive the face side.
- `HitRecord::new(ray, t, point, outward_normal, material)` still turns `normal` against the ray and stores the outward normal and the material. The record holds no `front_face`, `u` or `v`.

### Scene and materials
- `scene()` adds the glass sphere at `(-0.85, -0.25, -1.3)` with radius `0.25` and refraction index `1.5`, after the metal sphere. The centre sphere, ground and metal sphere keep their materials and values.
- Material tests build `HitRecord` literals, which carry the outward normal; the other literals adapt to the new field without changing their assertions.

### Release adaptation
- The release record drops `outward_normal` and carries `front_face`. `Dielectric` then replaces the direction-and-outward-normal dot product with `hit.front_face` and keeps `hit.normal` for the cosine, refraction and reflection. The material test literals gain `front_face`, `u` and `v`.
