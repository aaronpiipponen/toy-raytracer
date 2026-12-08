# Choose how many samples each pixel takes

The program averages several rays per pixel, and the number is something you can choose. Right now
the scene has no random scattering yet, so a higher count costs more time but does not visibly
change the picture. That is the honest state of this branch.

Render the same small scene at different sample counts and compare what you see and how long each
takes. The goal is to confirm that the sample count is accepted and used, that the default is 16,
and that a finished image is still produced at any accepted count.
