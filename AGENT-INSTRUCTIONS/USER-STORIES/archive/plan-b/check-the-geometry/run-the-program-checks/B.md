# Run the geometry checks - detailed check

## Step 1

Run the command `~/.cargo/bin/cargo build`.

Expected: it finishes with exit code 0. The last build line reports that the program finished, and
no line reports a compile error.

## Step 2

Run the command `~/.cargo/bin/cargo test`.

Expected: it finishes with exit code 0.

## Step 3

Find the summary of the checks in the output.

Expected: a line reading `test result: ok. 14 passed; 0 failed` (the rest of the line, such as the
number ignored, filtered out and the time taken, may differ). The command reports 14 checks passed
and none failed.

## Step 4

Read through the list of checks above the summary.

Expected: every listed check is marked `ok`. None is marked `FAILED`, and no check is left out of
the run.

## Step 5

Look for anything after the summary that reports a problem.

Expected: no failing check and no error message; the command ends quietly with exit code 0.
