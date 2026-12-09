# Watch the progress line

A render at full size takes long enough that a silent program looks like it has hung. While it works,
the raytracer reports how much of the picture is finished on its error output, updating one line
instead of printing a new line for every row.

Your goal is to start a render, watch the progress line rise to the end, and confirm that standard
output stays empty while the finished picture is written only to its file.
