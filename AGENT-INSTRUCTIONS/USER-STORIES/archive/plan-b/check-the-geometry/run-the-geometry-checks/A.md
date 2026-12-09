# Run the geometry checks

The raytracer's geometry has three promises that the flat-coloured picture cannot show directly.
First, every place a ray hits knows whether it struck the front or the back of the surface, and the
normal it reports always points back against the ray. Second, every hit knows where on the surface
it landed, as two coordinates between 0 and 1: around a sphere by latitude and longitude, across a
plane by position in the plane, and inside a triangle by how close the point is to each corner.
Third, every object reports an axis-aligned bounding box, and the scene tests that box before
testing the object so it can skip anything the ray cannot reach; an infinite plane has no box and is
always tested.

Those behaviours are not visible in the picture, so the project carries its own small checks for
them. Your goal is to run those checks and confirm they all pass, so the geometry behaves as
promised.
