# Run the program's checks - detailed check

## Step 1

Run the command `cargo test`.

Expected: it finishes with exit code 0.

## Step 2

Find the summary of the checks in the output.

Expected: a line reading `test result: ok. 10 passed; 0 failed` (the rest of the line, such as the
number ignored and the time taken, may differ). The command reports 10 checks passed and none
failed.

## Step 3

Read through the list of checks above the summary.

Expected: every listed check is marked `ok`. None is marked `FAILED`, and no check is left out of
the run.

## Step 4

Look for anything after the summary that reports a problem.

Expected: no failing check and no error message; the command ends quietly with exit code 0.
