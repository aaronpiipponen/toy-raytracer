# Build the program — detailed steps

Run every command from the project root, exactly as written.

1. Run `/home/opc/.cargo/bin/cargo build`.
   **Expected:** the command exits with status 0. Standard output is empty. Standard error holds
   Cargo's ordinary compilation lines and ends with a line saying the build finished; no line
   contains `error` and there is no failure summary.

2. Run `/home/opc/.cargo/bin/cargo build` a second time.
   **Expected:** the command exits with status 0 again. Standard output is still empty, and standard
   error again finishes without an error, so building twice in a row does not break the build.

3. Run `/home/opc/.cargo/bin/cargo build` once more.
   **Expected:** the same clean result: status 0, empty standard output, and a final line on
   standard error saying the build finished.
