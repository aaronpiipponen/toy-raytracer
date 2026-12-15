# Materials

Every object carries a material, and a hit ray scatters by that material's rules.

## The material contract

`Material` in `src/material.rs` has one method:

```rust
fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
```

`Some((attenuation, scattered))` multiplies the running colour by the attenuation
and continues along the scattered ray from the hit point.
`None` means the ray is absorbed and contributes black.
Objects share materials as `Rc<dyn Material>`.
A helper reflects a vector about a normal, and a helper returns a random unit
vector from the seeded generator. Both are private to the module.

## Diffuse

`Lambertian` attenuates by its `albedo`.
Its scattered direction is the surface normal plus a random unit vector; the sum
is not normalized.
If that sum is near zero, the direction is the normal itself, so the ray never
scatters along a zero vector.

## Metal

`Metal` attenuates by its `albedo` and reflects the incoming direction about the
normal.
It adds a random unit vector scaled by `fuzz`: 0 gives a perfect mirror and 1
gives the roughest reflection, with `Metal::new` clamping `fuzz` to 0..=1.
If the result points into the surface, the ray is absorbed.

## Glass

`Dielectric` holds a `refractive_index` and does not attenuate; its attenuation
is white.
`HitRecord::front_face` tells it whether the ray is entering or leaving, which
sets the refraction ratio to `1 / refractive_index` or `refractive_index`.
The record's normal already faces against the ray, so the normal is used in the
glass's frame as stored.
On total internal reflection it reflects.
Otherwise it chooses reflection or refraction with Schlick's approximation,
compared against a random value from the seeded generator.
Refraction follows Snell's law.

## Bounce limit

`ray_colour` in `src/main.rs` follows at most 50 bounces.
A ray still bouncing at the limit is black.
See [rendering](/docs/rendering.md) for the loop itself.
