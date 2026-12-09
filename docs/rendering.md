# Rendering

The renderer traces jittered camera rays through one fixed scene and writes their averaged, gamma-corrected colors as an image.

## The render pipeline

The command line sets the image size, sample count and output format. The renderer takes sample rays from the camera, asks the scene for the nearest hit, scatters by the hit material, and writes the averaged pixels through the image writer.

![The render pipeline: the command line feeds settings to the renderer, which takes sample rays from the camera, asks the scene for the nearest hit, scatters by the hit material, and sends pixels to the image writer.](/docs/diagrams/render-pipeline.svg)

The [command line](/docs/command-line.md) page lists the options and their defaults.

## Camera and viewport

The camera sits at the origin and looks down the negative z axis. Its viewport is 2 units high, and its width is 2 times the image's aspect ratio, so the default 400 by 200 image has a viewport 4 units wide. The viewport lies one unit in front of the origin.

A viewport point has coordinates `u` and `v`, both in `0..=1` from the lower left. The render loop maps a pixel sample to a viewport point and asks the camera for the ray from the origin through it.

## The fixed scene

The scene holds four spheres and one triangle:

| Object | Center or vertices | Radius | Material |
|---|---|---|---|
| Center sphere | `(0, 0, -1)` | 0.5 | Diffuse, `(0.7, 0.3, 0.3)` |
| Ground sphere | `(0, -100.5, -1)` | 100 | Diffuse, `(0.8, 0.8, 0.8)` |
| Metal sphere | `(0.85, -0.25, -1.3)` | 0.25 | Metal, `(0.8, 0.8, 0.8)`, fuzz 0.3 |
| Glass sphere | `(-1.1, 0, -1)` | 0.5 | Glass, index 1.5 |
| Triangle | `(-1.2, 1.2, -2)`, `(1.2, 1.2, -2)`, `(0, 2, -2)` | | Diffuse, `(0.6, 0.6, 0.6)` |

The ground sphere is large and sits mostly below the view, so its upper surface reads as a plane.

## The ray path

A render starts with the color white. Each step finds the nearest hit at a distance in `0.001..infinity`. The lower bound stops a scattered ray from hitting the surface it left at zero distance.

On a hit, the material returns an attenuation and a scattered ray. The attenuation multiplies the accumulated color, and the scattered ray becomes the next ray. A material that returns nothing ends the path in black. A path that scatters 50 times also ends in black. The sky gradient is returned only when a ray misses every object.

On a miss, the sky color mixes white and `(0.5, 0.7, 1)` by `0.5 * (direction.y + 1)`, with the direction normalized first. A ray that points down is white, a horizontal ray is halfway, and a ray that points up is blue.

The scene list visits every object. An object with a bounding box is tested against that box first, and the object is skipped when the ray misses the box. An infinite plane has no bounding box and is always tested. The search narrows to the nearest hit found so far, so an object visited after the nearest hit is tested only up to that distance.

## Materials

Every material returns an attenuation and a direction for the scattered ray. All three use the same random generator.

### Diffuse

The diffuse material scatters along the surface normal plus a random unit vector, and it attenuates by its albedo. It always scatters.

### Metal

The metal material reflects the unit incoming direction about the normal, then adds the fuzz factor times a random unit vector. A fuzz of 0 gives a mirror reflection. A scattered direction that points into the surface is absorbed, which ends the path in black. The material attenuates by its albedo.

### Glass

The glass material refracts by its refractive index. The ratio is the reciprocal of the index when the ray enters the surface and the index itself when the ray leaves. When the refracted angle has no solution, the ray reflects by total internal reflection. Otherwise the material computes a reflectance by Schlick's approximation and reflects when a random draw falls below it, else it refracts. Glass does not attenuate, so its attenuation is white.

## Sampling and gamma

Each pixel averages the colors of its samples. A sample point is jittered inside the pixel:

```text
u = (column + random - 0.5) / (width - 1)
v = (row + random - 0.5) / (height - 1)
```

The render loop visits rows from the top of the image to the bottom and columns from left to right. It writes each finished row to the progress line on standard error.

The average color is clamped to `0..=1`, its square root is taken for gamma 2 correction, and the result is scaled to 0 to 255. The image is built in row order from the top.

## Reproducibility

The renderer creates one random generator at the start of each render, seeded with the fixed value 7. Every jitter and every material draw comes from that generator in render order. The same options produce the same pixels and the same file bytes.

The seed is fixed, so the sample count and image size decide how many draws happen before each pixel. A change to either changes the pixels that follow.

## Output

The averaged pixels become one image file in the format the command line selects. The PNG writer builds an 8-bit RGB image with one image data chunk. That chunk holds zlib data made of stored, uncompressed deflate blocks, with a CRC-32 for each chunk and an Adler-32 for the zlib stream. The PPM writer emits a `P3` text file with 8-bit channels.

Both writers receive the same pixel buffer, so a PNG and a PPM rendered with the same options hold the same colors.
