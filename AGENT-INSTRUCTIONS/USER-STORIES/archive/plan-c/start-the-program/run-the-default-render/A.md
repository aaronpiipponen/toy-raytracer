# Run the default render

The raytracer draws its one fixed scene and saves the picture to a file. Run with no options, it
uses its own defaults and reports how far along the render is while it works. The picture belongs in
its file, not on the screen, so the screen's ordinary output should stay free of image data.

Your goal is to run the program the simplest way a new user would, with no options at all, and judge
the run by what the command reports: that it completes, that the ordinary output stays empty, and
that the progress reaches the end. You cannot open files or run other programs; the only commands
you can run are `/home/opc/.cargo/bin/cargo build`, `/home/opc/.cargo/bin/cargo test` and
`/home/opc/.cargo/bin/cargo run --release`. Explore by running the
default render more than once.
