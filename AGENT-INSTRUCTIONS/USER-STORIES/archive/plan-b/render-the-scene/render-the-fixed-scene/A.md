# Render the fixed scene

The program is a small raytracer that draws one fixed scene at 200 pixels wide by 100 pixels high.
The scene holds a sphere in the centre, a very large sphere that forms the ground below it, and a
triangle standing to the right of the centre sphere. Every surface is shaded by the direction its
normal points in, so the picture is made of soft colour gradients, with a blue sky above. The
program prints the finished picture as plain-text PPM image data on standard output.

Render the scene and confirm the program produces one complete, well-formed image at its usual size,
with the triangle visible beside the centre sphere. Explore the output freely; the image is written
as text, not saved to a separate picture file.
