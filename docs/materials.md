# Materials

How a hit surface decides the ray's next direction and how much colour it passes on.

## The material contract

`Material` in `src/material.rs` has one method:

```rust
fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>;
```

`Some((attenuation, scattered))` multiplies the running colour by `attenuation` and continues with
`scattered` from the hit point. `None` means the ray is absorbed and the pixel becomes black along
that path. Every object holds its material as `Rc<dyn Material>`, and `HitRecord::new` puts a clone
of that handle on the record.

## Diffuse

`Lambertian` scatters in the surface normal plus a random unit vector and gives back its albedo as
the attenuation. The sum is deliberately not normalized; the random vector comes from
`random_unit_vector`, which draws points in a cube and rejects those outside the unit ball.

## Metal

`Metal` reflects the incoming direction about the normal, then adds a random unit vector scaled by
`fuzz`, which is in 0..=1. `fuzz = 0` is a perfect mirror. If the result points into the surface
(`dot(normal) <= 0`), the ray is absorbed. The attenuation is the albedo.

## Glass

`Dielectric` uses `front_face` to tell entering from leaving. It keeps the hit normal, which already
points against the ray, and chooses a ratio of `1 / refractive_index` on entry and
`refractive_index` on exit. Snell's law gives the refracted direction. When the refracted ray cannot
exist (`ratio * sin(theta) > 1`), the surface reflects instead; that is total internal reflection.
Otherwise it reflects with Schlick's approximation:

```text
r0 = ((1 - ratio) / (1 + ratio))^2
reflectance = r0 + (1 - r0) * (1 - cos(theta))^5
```

The generator decides whether to reflect or refract by comparing a value in 0..1 with that
reflectance. Glass does not attenuate: its attenuation is white.

## Bounce limit

`ray_colour` follows scattered rays for up to 50 bounces, multiplying the running colour by each
attenuation. A ray that is still bouncing at the limit is black. See `/docs/rendering.md` for the
loop and the sky.
