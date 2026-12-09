# Run the automated checks

Run every command from the project root, exactly as written.

1. Run `/home/opc/.cargo/bin/cargo test`.
   **Expected:** the command exits with status 0. Standard output reports that the checks ran and
   ends with a summary saying the result is fine, with one or more checks passed and none failed; no
   check is reported as failed or ignored. Standard error holds only Cargo's ordinary build lines:
   no compile error and no panic text.

2. Run `/home/opc/.cargo/bin/cargo test` again.
   **Expected:** the command exits with status 0 again. Standard output again reports the same
   clean result, every check passing and none failing, and standard error holds only ordinary build
   lines. Running the checks twice does not change the result.
