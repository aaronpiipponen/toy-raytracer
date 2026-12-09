# Run the default render

Run every command from the project root, exactly as written.

1. Run `/home/opc/.cargo/bin/cargo run --release`.
   **Expected:** the command exits with status 0. Standard output is empty: no image data, pixel
   numbers or status text appears there. Standard error first holds Cargo's ordinary build lines,
   then a progress line reporting the share of rows done; it climbs to `100%` and ends with a line
   break, so later output is not glued onto it. The line may be rewritten in place with carriage
   returns rather than printed as a new line for every row.

2. Run `/home/opc/.cargo/bin/cargo run --release` again.
   **Expected:** the command exits with status 0 again. Standard output is still empty, and
   standard error again shows the progress climbing to `100%` and ending cleanly. A second default
   run behaves the same as the first and reports no error.
