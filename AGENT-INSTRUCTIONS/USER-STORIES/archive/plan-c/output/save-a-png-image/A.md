# Save the render as a PNG

You have a small raytracer that renders one fixed scene and writes the picture to an image file
instead of printing it. You run it from a terminal inside its project folder. The program takes the
picture width, the picture height, the sample count, the output path and the image format on its
command line, and it writes only to the file you name.

Your goal is to run a render at a size you choose and get back a real PNG file at the path you asked
for, with nothing else printed on standard output. The sample count is accepted; today every sample
count produces the same picture bytes because the sampling work that consumes it is not in this
program yet, so the count changes the work done rather than the visible result.
