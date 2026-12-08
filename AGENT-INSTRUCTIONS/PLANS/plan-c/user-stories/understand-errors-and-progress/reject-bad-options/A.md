# Get a clear refusal for bad options and values

You mistype an option or give a value the program cannot use. It should stop, tell you what was
wrong and show how the command line is supposed to look, rather than rendering or writing a broken
file.

Try the bad inputs one at a time, each pointing at a file that should not appear. The goal is to
confirm that every kind of bad option or value is rejected with a non-zero exit, a usage line on
standard error, nothing on standard output, and no output file.
