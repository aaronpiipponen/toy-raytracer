# Run the program's checks

The raytracer draws one fixed scene whose surfaces are matte, metal and glass. The project ships
with its own checks for how those surfaces send a ray onward: a matte surface scatters around its
normal and keeps its colour, a metal surface reflects and drops a reflection that points into the
surface, and a glass surface reflects a steep ray and continues straight through a head-on entry.
The checks also confirm that the top of the picture is sky and that a render with a fixed seed
repeats itself.

Run the checks and confirm they all pass.
