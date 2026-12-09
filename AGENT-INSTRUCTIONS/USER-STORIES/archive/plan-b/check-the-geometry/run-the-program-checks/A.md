# Run the geometry checks

The raytracer is a small dependency-free Rust program. The geometry work gave every hit a face
side and a normal that always points back against the ray, gave it texture coordinates, added
infinite planes and triangles as shapes the scene can hold, and made the scene skip an object whose
bounding box the ray misses before it tests the object itself. A plane has no box, so it is always
tested.

The project ships with its own checks for this behaviour: a ray that hits a sphere from outside and
one that hits it from inside, the texture coordinates on a sphere, a plane and a triangle, a ray
that misses a plane, a ray that misses a triangle, a box the ray crosses and one it passes beside,
and the scene skipping an object whose box the ray misses. Two more checks confirm the centre of
the fixed picture shows the sphere and the top row is sky.

Build the program and run its checks, then confirm every check passes.
