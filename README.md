# toy-raytracer

A small, dependency-free Rust raytracer that renders one fixed scene.

```sh
cargo run -- --output render.png
cargo run -- --width 800 --height 400 --samples 32 --output scene.ppm
cargo test
```

The defaults are 400 by 200 pixels, 16 samples per pixel and `render.png`.
`--format png|ppm` selects the output format explicitly; otherwise the output
file's extension selects it. `docs/requirements.md` states what the finished
program does.
