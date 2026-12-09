# See the whole fixed scene

This is a small raytracer with no dependencies. It draws one fixed picture and writes it to standard
output as a text PPM image (the plain `P3` format): 200 pixels wide, 100 tall, one line per pixel.
There is no command line and nothing to configure. Running the program renders exactly that one
scene.

The scene has a small sphere in the middle, a very large sphere that forms the ground, and a flat
triangle standing to the left of centre. Each surface is coloured by the direction it faces, over a
blue sky that fades from near-white at the horizon to blue overhead. A flat surface facing the
camera, like the triangle, takes one single colour across its whole area.

Your goal is to run the program and its checks to confirm two things. From the run, confirm the
header and the visible start of the picture. From the checks, confirm that the triangle is in the
fixed scene and that the picture is complete and well formed. Explore the output freely. You do not
need to understand the code.
