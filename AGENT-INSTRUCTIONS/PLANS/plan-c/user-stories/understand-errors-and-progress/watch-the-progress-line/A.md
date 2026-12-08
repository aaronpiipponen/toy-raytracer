# Watch the progress line

A default render takes long enough that silence would look like a hang. While the program works it
reports how much of the image is done, updating one line rather than printing a new one for every
row.

Run a render and observe the feedback before it finishes. The goal is to confirm that progress goes
to standard error only, that it climbs to completion, and that standard output carries nothing.
