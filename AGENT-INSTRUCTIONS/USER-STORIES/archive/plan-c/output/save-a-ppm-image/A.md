# Save the render as a PPM

The raytracer can also write its picture in the older plain-text PPM format, which people sometimes
prefer for scripting and diffing. You still run the program from a terminal inside its project
folder, and the command line still takes the picture size, the sample count, the output path and the
image format.

Your goal is to ask for the PPM format explicitly and get back a PPM file whose header describes the
same picture size you asked for, with nothing printed on standard output.
