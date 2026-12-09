# Build the program

This is a small raytracer written in Rust. It draws one fixed scene and writes the picture to
standard output as a plain text PPM image. The program takes no options on this branch: running it
renders the one scene at its built-in size.

Your goal is the first thing anyone does with it: build it and see that it compiles cleanly. You
cannot open files or run other programs; the only commands you can run are
`/home/opc/.cargo/bin/cargo build`, `/home/opc/.cargo/bin/cargo test` and
`/home/opc/.cargo/bin/cargo run --release`. Explore the build by running it more than once and
noticing what Cargo reports.
