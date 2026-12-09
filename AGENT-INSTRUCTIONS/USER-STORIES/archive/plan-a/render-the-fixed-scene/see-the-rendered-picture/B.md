# See the rendered picture — detailed steps

Run every command from the project root, exactly as written.

1. **Render the scene.**
   Run: `/home/opc/.cargo/bin/cargo run --release`
   Expected: exit code `0`. Standard error holds only Cargo's ordinary build and run lines, with no
   panic text. Standard output begins with the header: `P3` on the first line, `200 100` on the
   second, `255` on the third. Every following line is one pixel: three whole numbers from 0 to 255.
   The first pixel line is the top-left sky pixel, whose third number (blue) is greater than its
   first number (red). The output is long; the tool may print `[output truncated]` after roughly the
   first 1,100 pixel lines, so only this start is inspected here.

2. **Render it again.**
   Run: `/home/opc/.cargo/bin/cargo run --release`
   Expected: exit code `0` again, the same header, and the same first pixel lines. Because every
   random value comes from one fixed sequence, a second run starts identically and reports no error.

3. **State the reference.**
   The pinned expectations are: exit code `0`, the header `P3`, then `200 100`, then `255`, three
   whole numbers from 0 to 255 on every visible pixel line, and a first pixel line whose blue is
   greater than its red. No reference image or checksum is compared. The diffuse, metal and glass
   surfaces lie further down the output than the tool shows, and the material checks cover them.
