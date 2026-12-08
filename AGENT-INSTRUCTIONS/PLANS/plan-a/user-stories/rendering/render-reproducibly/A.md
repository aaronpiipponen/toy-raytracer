# Render reproducibly

This project is a small raytracer: a program that draws a picture by following light rays into one
fixed scene. On this branch it takes no options and prints the picture to standard output as a PPM
image.

The scene uses randomness: each pixel averages 16 rays jittered inside the pixel, and the surfaces
scatter rays in random directions. All of that randomness comes from one seeded source with a fixed
seed, so the picture must be identical every time the program runs. Your goal is to render twice and
confirm that the two images match, and that the project's own checks pass.
