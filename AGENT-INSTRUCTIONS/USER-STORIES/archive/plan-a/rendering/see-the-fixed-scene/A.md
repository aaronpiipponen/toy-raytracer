# See the fixed scene

This project is a small raytracer: a program that builds a picture by following light rays from a
camera into one fixed scene. On this branch it takes no options. Running it prints a PPM image, a
simple text picture format, to standard output.

The fixed scene holds a red ball in the middle, a grey-blue floor, a metal ball on the right and a
glass ball on the left, all in front of a blue-white sky. The image is 200 pixels across and 100 down.
Each pixel averages 16 rays jittered inside it, and the printed tones are gamma 2 corrected.

Your goal is to run the program and confirm that it prints a well-formed image of that scene: the sky
at the top, the red ball in the middle and the grey-blue floor at the bottom, with bright,
gamma-corrected tones and soft edges rather than a raw one-ray-per-pixel picture.
