# toy-raytracer

A small, dependency-free Rust raytracer that renders one fixed scene.

```sh
cargo run
cargo run -- --width 800 --height 400 --samples 32 --output scene.ppm --format ppm
cargo test
```

A default run writes `render.png` at 400 by 200 with 16 samples. `--output` picks the path and
`--format png|ppm` picks the format; without `--format`, the path's extension decides.
`docs/requirements.md` states what the finished program does.
