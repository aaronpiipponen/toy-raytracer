# Run the geometry checks — detailed steps

Run the command from the project's working directory.

1. **Run the project's checks.**
   Run: `/home/opc/.cargo/bin/cargo test`
   Expected: exit code `0`. Cargo lists one check per line and every one is reported `ok`, and the
   summary line reads `test result: ok` with `0 failed`. No check is ignored or left unrun.

2. **Confirm the face-side checks.**
   In the listed checks, find the ones about a ray arriving at a sphere from outside and a ray
   starting inside it.
   Expected: both are `ok`. One confirms that a hit from outside records the front face and a normal
   pointing back at the ray; the other confirms that a hit from inside records the back face while
   the normal still points back against the ray.

3. **Confirm the texture-coordinate checks.**
   In the listed checks, find the ones about where a hit lands on a sphere, a plane and a triangle.
   Expected: all are `ok`, each confirming the two surface coordinates sit between 0 and 1 and have
   the expected position for that shape — around the sphere by latitude and longitude, in the plane
   by position, and in the triangle by its corner weights.

4. **Confirm the bounding-box checks.**
   In the listed checks, find the one about an object whose bounding box the ray misses and the one
   about an object that has no box.
   Expected: both are `ok`. The first confirms the scene skips the object without calling into it;
   the second confirms an object with no box, like an infinite plane, is still tested and still hit.
