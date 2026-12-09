# See the rendered picture

This is a small raytracer with no dependencies. It draws one fixed scene and writes the picture to
standard output as a text PPM image in the plain `P3` format: 200 pixels wide, 100 tall, one line
per pixel, each line three whole numbers for red, green and blue. Each pixel averages sixteen
jittered rays and the colour is gamma-corrected, so edges soften instead of stair-stepping. The
program takes no options; running it renders exactly that one scene.

The scene has a diffuse red sphere in the middle, a very large diffuse grey sphere that forms the
ground, a metal sphere to the right and a glass sphere to the left, all under a blue sky that fades
from near-white at the horizon to blue overhead.

Your goal is to run the program and judge the start of its output: that it completes cleanly and
that the picture begins with a correct header and the top of the sky. The picture is a very long
stream of numbers, so the tool that shows you the output may stop partway through and print a note
that it truncated; only the beginning is expected to be visible, and the material checks cover the
surfaces further down. You cannot open files or run other programs; the only commands you can run
are `/home/opc/.cargo/bin/cargo build`, `/home/opc/.cargo/bin/cargo test` and
`/home/opc/.cargo/bin/cargo run --release`. Explore by running the render more than once.
