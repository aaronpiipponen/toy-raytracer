## Phase R1 - Closing-survey follow-ups

**Status:** done.
**Depends on:** C1 and C3.

**Frozen contract later phases depend on:**
- The four accepted items of `findings/closing-survey-2026-12-08.md` are closed with no product
  behavior change and no new test function. The three integration tests in `tests/cli.rs` and the two
  unit tests in `src/main.rs` keep their names and their count.
- The `ray_colour` doc comment in `src/main.rs` is one imperative sentence describing the return value.
  The style guide requires an imperative sentence for a function and a noun phrase for a type, so the
  over-broad C3 statement that every doc comment in `src/main.rs` opens that way is corrected here:
  only the function comment changed, and the `Format` and `Settings` comments keep their noun phrases.
- `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit` requires the usage line on
  standard error by matching a line that starts with `usage: toy-raytracer`; it does not pin the rest
  of the wording and keeps the non-zero exit and no-output-file assertions.
- `writes_a_png_whose_pixels_match_the_ppm_render` asserts the independent known vector
  `crc32(b"IEND") = 0xAE42_6082`, so a shared error in the writer's and the test's checksum code cannot
  pass by agreeing with itself. No other vector was added.
- `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` checks all eight PNG
  signature bytes, `89 50 4E 47 0D 0A 1A 0A`.
- `decode_idat` accepts any valid zlib deflate stream structurally (compression method 8, no preset
  dictionary, header check bits divisible by 31) instead of pinning the writer's `0x78 0x01` header. It
  still parses stored deflate blocks and verifies the Adler-32 trailer.
- Deferred to the release, unchanged by this phase: pre-existing documentation style, British spelling
  in prose, the stale workspace agent descriptions, and the `gates.md` fallback already in
  `docs-pass.md`.

**Exit:** the four accepted survey items are fixed, no test function was added, and the rendered image
and command-line behavior are unchanged.
