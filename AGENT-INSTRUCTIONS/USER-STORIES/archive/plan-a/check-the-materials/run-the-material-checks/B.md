# Run the material checks — detailed steps

Run every command from the project root, exactly as written.

1. **Run the project's checks.**
   Run: `/home/opc/.cargo/bin/cargo test`
   Expected: exit code `0`. Cargo lists one check per line and every one is reported `ok`. The
   summary for the program's checks reads `test result: ok` with `12 passed`, `0 failed` and
   `0 ignored`; the later summary for documentation examples reports `ok` with no failures. No
   check is reported as failed, ignored or filtered out. Standard output holds no panic text, and
   standard error holds only Cargo's ordinary build lines.

2. **Confirm the diffuse check.**
   Find the check about a matte surface.
   Expected: it is `ok`. It confirms that a diffuse surface keeps its own colour as the attenuation
   and sends the scattered ray away from the surface, not into it.

3. **Confirm the metal checks.**
   Find the two checks about a mirror surface: one with no blur at all, one whose reflection points
   into the surface.
   Expected: both are `ok`. The first confirms that an unblurred mirror sends the ray back in the
   exact mirror direction about the normal and keeps its colour. The second confirms that a
   reflection pointing into the surface is absorbed, so the surface returns no scattered ray.

4. **Confirm the glass checks.**
   Find the three checks about glass: a ray entering at an angle, a ray leaving past the critical
   angle, and a ray arriving at a grazing angle.
   Expected: all are `ok`. They confirm, in order, that glass bends an entering ray by Snell's law
   with its refraction index, that a ray leaving too steeply is reflected back inside instead of
   refracting, and that a ray arriving almost along the surface is reflected by Schlick's
   approximation. Glass does not darken the ray: the attenuation is white in all three.

5. **Confirm the sampling and reproducibility checks.**
   Find the checks about rendering: the same options twice, one sample against sixteen samples, and
   the fixed random sequence.
   Expected: all are `ok`. The first confirms that rendering the same options twice gives identical
   pixels, the second that the sample count changes the pixels, and the third that the same seed
   gives the same random sequence. Together they show the picture is reproducible.

6. **State the reference.**
   The pinned expectations for this story are: exit code `0`, twelve program checks passed, none
   failed, none ignored, and the diffuse, metal, glass, sampling and reproducibility checks all
   `ok` as described above. No other check is needed and none is compared.
