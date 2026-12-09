# Documentation pages

The toy raytracer's documentation set is:

- `README.md`, the root page, governed by `AGENT-INSTRUCTIONS/BUILDING/README-GUIDE.md`.
- `docs/requirements.md`, the normative list of what the program does.
- `docs/usage.md`, how to build, run and configure a render.
- `docs/rendering.md`, the rendering model, with its diagram in `docs/diagrams/`.
- `docs/architecture.md`, the developer map of modules and tests.

The diagram directory is `docs/diagrams/`. README images and the logo live in `docs/assets/`, with
the chosen logo at `docs/assets/brand/logo.svg` and candidates while one is chosen under
`docs/assets/brand/candidates/`. The workspace publishes no documentation, keeps no index, and has
no translated interface strings.

A phase that changes the command line updates `README.md` and `docs/usage.md`. A phase that changes
rendering behavior updates `docs/requirements.md` and `docs/rendering.md`.
