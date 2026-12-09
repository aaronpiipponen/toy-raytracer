# Reject a bad option

The command line is small and strict on purpose. When you mistype an option or ask for something the
program does not understand, it should tell you what is wrong and stop, rather than quietly rendering
something approximate.

Your goal is to give the program an option it does not know and confirm that it refuses, explains
itself, and exits with a failure status without writing an image.
