# See the three materials

This project is a small raytracer: a program that draws a picture by following light rays into one
fixed scene. On this branch it takes no options and prints a PPM image, a simple text picture, to
standard output.

The scene is built to show three kinds of surface: a matte red ball in the middle, a matte grey-blue
floor under everything, a shiny metal ball on the right and a glass ball on the left, all in front of
a blue-white sky. Your goal is to tell the four surfaces apart by their pixels: the matte ones shade
gently, the metal one mirrors the sky, and the glass one lets the colours behind it show through.
