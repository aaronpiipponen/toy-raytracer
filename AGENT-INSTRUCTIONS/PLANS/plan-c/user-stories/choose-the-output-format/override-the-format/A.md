# Force the format regardless of the file name

The format normally comes from the output file's extension. You can also name the format
explicitly, and the explicit choice wins even when the extension says something else.

Render the same small scene with mismatched extension and format in both directions, and with a
plain extension. The goal is to confirm that `--format` is honoured over the file extension and
that the extension alone still chooses the format when no explicit one is given.
