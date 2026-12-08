# Report an output path it cannot write

You ask for the image in a place that does not exist. The program should say that it could not write
the file and exit non-zero, not crash and not pretend everything worked.

Run a valid render that points at an impossible path. The goal is to confirm the failure is reported
as a clear error and that nothing is written.
