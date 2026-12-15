## Phase A1 - Diffuse and metal materials (done)

**Status:** done. Frozen contract only; current source owns signatures and values.

- Every object carries a material: `HitRecord` holds the hit object's material as `Rc<dyn Material>`
  and `Sphere` puts its material on every record it returns.
- `Material::scatter` returns an attenuation and a scattered ray starting at the hit point, or
  nothing when the ray is absorbed. The render loop in `src/main.rs` knows only that trait: it
  multiplies attenuation along the path, returns black on absorption or after 50 bounces, and
  multiplies the sky colour on a miss.
- Diffuse (`Lambertian`) scatters around the normal by the unit random vector plus the normal,
  unnormalised, and always returns its albedo. Metal reflects about the normal and adds the unit
  random vector times its fuzz, absorbing a reflection that points into the surface.
- All randomness flows through the one seeded generator `render` creates; the same seed renders
  identical bytes. Output bytes apply gamma 2 (square root) to the clamped channel.
- The scene holds a diffuse centre sphere, a diffuse ground sphere and a metal sphere resting on
  the ground at the right.
- `HitRecord` is not `Copy` any more; the scene list borrows the nearest record to read its `t`.
