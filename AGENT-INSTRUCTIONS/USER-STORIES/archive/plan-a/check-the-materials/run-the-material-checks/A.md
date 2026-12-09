# Run the material checks

The raytracer's surfaces have four material promises. Diffuse surfaces are matte: they scatter a
ray in a random direction around the surface normal and keep their own colour. Metal surfaces are
mirrors blurred by a fuzz factor, and a reflection that points back into the surface is absorbed.
Glass surfaces bend a ray by their refraction index, reflect it when it cannot leave, and otherwise
choose between reflecting and bending by how squarely the ray arrives. Each pixel averages sixteen
rays jittered inside the pixel, and every random value comes from one fixed random sequence, so the
same run always gives the same picture. A ray that keeps bouncing is cut off after fifty bounces.

Most of that cannot be seen by reading the long stream of numbers the render prints, so the project
carries its own small checks for the scattering behaviour. Your goal is to run those checks and
confirm every one passes, and to recognise the checks that cover the diffuse, metal, glass and
reproducibility promises. You cannot open files or run other programs; the only commands you can
run are `/home/opc/.cargo/bin/cargo build`, `/home/opc/.cargo/bin/cargo test` and
`/home/opc/.cargo/bin/cargo run --release`.
