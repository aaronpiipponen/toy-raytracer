# Rendering

This page describes how a render turns the fixed scene into pixel colors through sampling, bouncing, and material scattering.

## Render pipeline

The diagram shows one render from command line settings to the output file write. The prose in the sections following the diagram states each step in full.

![Settings feed a sampling loop, camera rays, a hit test, a scatter loop, sky or absorption, gamma conversion, and a PNG or PPM write in sequence.](</docs/diagrams/render-pipeline.svg>)

## Camera and rays

The camera is a pinhole camera at the origin `(0, 0, 0)`, facing the negative z axis. The viewport has height 2 and width `2 × aspect ratio`, where the aspect ratio is image width divided by image height. The horizontal span runs along the x axis and the vertical span runs along the y axis. The lower left corner of the viewport sits one unit in front of the origin on the negative z axis, offset by half the horizontal span and half the vertical span.

A ray for viewport coordinates `(u, v)` starts at the origin. Both coordinates range from 0 to 1 from the lower left corner. The direction equals the lower left corner plus `horizontal × u` plus `vertical × v`, minus the origin. Ray directions carry no normalization step at creation, so direction lengths vary across the viewport.

## Sampling and averaging

The render loop visits rows from the top of the image to the bottom and columns from left to right within a row. One seeded random generator serves the whole render and advances in visit order, first for pixel jitter and then for material scattering inside each sample.

Each pixel collects the configured number of samples, with a default of 16 samples. For every sample, the loop draws two jitter values. Each draw is a random float in 0 to 1 minus 0.5, giving a jitter in the range -0.5 to 0.5 in pixel units. The loop adds the jitter divided by width minus 1 to the column coordinate and divided by height minus 1 to the row coordinate, then asks the camera for a ray through the jittered coordinates.

The loop sums the color returned for every sample ray and divides the sum by the sample count. Each pixel therefore holds the average sample color for that pixel.

## Ray color and bounces

The ray color function follows one ray through at most 50 bounces. It starts with an accumulated multiplier color of `(1, 1, 1)`. At each bounce, it tests the current ray against the scene over the distance range 0.001 to infinity.

A miss ends the bounce loop at once. The returned color is the accumulated multiplier times the sky color for the current ray direction. The sky color blends pure white `(1, 1, 1)` and blue `(0.5, 0.7, 1)` by a factor `t`. The factor is `0.5 × (unit direction y + 1)`, so a ray pointing straight up gives blue, a ray pointing straight down gives white, and a horizontal ray gives the midpoint blend.

A hit passes the incoming ray and the hit record to the hit material. A scattered result multiplies the accumulated color component by component with the attenuation color and continues the loop with the scattered ray. The accumulated color is thus the product of the attenuation colors along the scattered path, in path order.

A material that absorbs the ray ends the loop with black, `(0, 0, 0)`, and the accumulated multiplier plays no part in the result. A ray that scatters on all 50 bounces also returns black after the loop ends, with the accumulated multiplier discarded.

## Material outcomes

| Material | Attenuation | Scattered ray | Absorption |
| --- | --- | --- | --- |
| Lambertian | Albedo color | Direction equals the hit normal plus a random unit vector, from the hit point | None. Scatter always returns a ray |
| Metal | Albedo color | Reflection of the unit incoming direction about the normal, plus a random unit vector times the fuzz factor, from the hit point | Absorbed when the scattered direction dotted with the normal is less than or equal to 0 |
| Dielectric | `(1, 1, 1)` | Reflected or refracted direction from the hit point, by the rule in the next paragraph | None. Scatter always returns a ray |

The Lambertian material ignores the incoming direction and scatters around the surface normal. The random unit vector comes from rejection sampling in the unit ball, so the diffuse direction varies from bounce to bounce.

The Metal material stores a fuzz factor. The scene uses a fuzz factor of 0.3 for the metal sphere. A fuzz factor of 0 gives an exact mirror reflection about the normal.

The Dielectric material divides by its refractive index on a front face and multiplies by the refractive index on a back face. The material reflects when refraction is impossible under Snell's law at the scaled angle, and reflects with probability given by a Schlick approximation otherwise. The remaining case refracts the ray. The scene dielectric sphere uses a refractive index of 1.5.

## Gamma and output bytes

After averaging, each color channel passes through gamma 2 correction at output time. The conversion clamps the channel to the range 0 to 1, takes the square root, multiplies by 255.999, and truncates to an integer byte. A channel value of 1 therefore maps to 255 and a channel value of 0 maps to 0. Values outside the range 0 to 1 clamp to the nearest endpoint before the square root.

The PNG writer applies the same conversion per channel and writes 8-bit RGB rows. The PPM writer applies the conversion per channel and writes decimal values. Both writers receive the averaged pixel colors and perform the conversion themselves.
