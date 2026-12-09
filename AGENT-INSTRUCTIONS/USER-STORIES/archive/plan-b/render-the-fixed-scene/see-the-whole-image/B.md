# See the whole fixed scene — detailed steps

Run every command from the project's working directory. Use exactly the commands below.

1. **Build the program.**
   Run: `/home/opc/.cargo/bin/cargo build`
   Expected: exit code `0`, and the last lines report a finished build with no errors.

2. **Run the checks.**
   Run: `/home/opc/.cargo/bin/cargo test`
   Expected: exit code `0`. Cargo lists one check per line and every one is reported `ok`. The
   summary line reads `test result: ok` with `0 failed`, and no check is ignored.

   Two of the checks cover this story. One casts the camera ray for a pixel inside the triangle
   through the fixed scene and confirms the hit is the triangle: the hit point lies on the `z = -1`
   plane, and the surface faces the camera with its normal pointing back along the ray. This proves
   the triangle is in the scene and the object-skipping shortcut lets the ray reach it. The
   other writes the rendered pixels into a buffer and confirms the header `P3`, `200 100` and `255`,
   exactly 20,003 lines, and three whole numbers from 0 to 255 on every one of the 20,000 pixel
   lines. This proves the whole picture is complete and well formed.

3. **Render and check the visible start.**
   Run: `/home/opc/.cargo/bin/cargo run --release`
   Expected: exit code `0`. Standard output starts with `P3`, then `200 100`, then `255`. The next
   line is the top-left sky pixel, whose third number (blue) is greater than its first number (red).
   The tester tool may show `[output truncated]` after roughly the first 1,100 pixel lines. Only
   this start is inspected. Step 2 covers the triangle and the completeness of the picture.

4. **State the reference.**
   The pinned expectations are the reference for this story: header `P3`, size `200 100`, maximum
   `255`, exactly 20,003 lines, three whole numbers from 0 to 255 on every pixel line, and the
   triangle hit described in step 2. No reference image or checksum is needed and none is compared.
