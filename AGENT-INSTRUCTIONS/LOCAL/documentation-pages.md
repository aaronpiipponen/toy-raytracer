# Documentation set

The toy raytracer's documentation is the root `README.md` and the pages under `docs/`:

- `docs/requirements.md` - what the finished program does; the section a change touches is required
  reading.
- `docs/usage.md` - how to run the program and what its command line, output and progress do.
- `docs/rendering.md` - how a render is assembled from rays, samples and materials.
- `docs/geometry.md` - the shapes, the hit record and the bounding boxes.
- `docs/image-formats.md` - how pixels become a PNG or a PPM file.
- `docs/development.md` - the module map, where to change what, and the checks.

A phase that changes the command line updates `docs/usage.md` and the usage in `README.md`. Images
live under `docs/assets/`: the logo in `docs/assets/brand/logo.svg`, the render-pipeline diagram in
`docs/assets/diagrams/`, and the example render in `docs/assets/renders/`.

## Glossary

| Term | Definition | Owner |
| --- | --- | --- |
| Ray | A half-line from an origin along a direction. | [Rendering](/docs/rendering.md) |
| Scene | The fixed set of objects the renderer draws. | [Rendering](/docs/rendering.md) |
| Hit record | The distance, point, normal, face side, texture coordinates and material of a ray's hit on a surface. | [Geometry](/docs/geometry.md) |
| Material | How a surface scatters an incoming ray. | [Rendering](/docs/rendering.md) |
| Albedo | The fraction of light a material reflects in each colour channel. | [Rendering](/docs/rendering.md) |
| Sample | One jittered ray cast through a pixel. | [Rendering](/docs/rendering.md) |
| Bounce | One scattering step of a ray in the bounce loop. | [Rendering](/docs/rendering.md) |
| Texture coordinates | The pair `(u, v)` in 0 to 1 that locates a point on a surface. | [Geometry](/docs/geometry.md) |
| Bounding box | An axis-aligned box that contains a shape and lets the scene skip a shape a ray misses. | [Geometry](/docs/geometry.md) |
| Progress line | The single standard-error line that reports the share of rows finished. | [Usage](/docs/usage.md) |
