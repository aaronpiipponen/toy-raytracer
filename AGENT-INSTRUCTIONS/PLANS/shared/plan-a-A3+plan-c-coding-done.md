# Shared design — pair plan-a-A3+plan-c-coding-done

Agreed by the plan-c (leader) and plan-a orchestrators, 2026-12-16. Both plans read this file.
Each plan reaches it with its own code on its own branch; commits never move between plan
branches, and no plan branch is merged, rebased or cherry-picked onto another. The releases
merge both into the integration branch and resolve textual conflicts by this design.

## The overlap

Both plans change `render` in `src/main.rs`. Plan-c (done) landed
`render(width, height, samples)` averaging one identical unjittered ray per pixel, behind its
`Settings` CLI (`--samples`), with an stderr row-progress line inside `render`. Plan-a landed the
bounce/material `ray_colour(ray, world, &mut Rng)` with one seeded generator and gamma-2 in
`to_byte`, and its planned A3 makes `render` average jittered rays sharing that generator through
the same `--samples` seam.

## Target shape of the shared code (at the release merge)

1. **Signature:** `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` —
   plan-c's landed signature. A3 adopts it and adapts plan-a's render callers and tests. No
   second settings type and no new option; the default 16 lives once in plan-c's constants.
2. **Loop, RNG, jitter (plan-a A3 owns):** one generator seeded once in `render` (plan-a's
   `SEED`) before the row loop. Draw order is pinned for reproducibility: rows top-to-bottom,
   columns left-to-right; per pixel, for each sample in `0..samples`, draw the jitter offsets
   first, build that sample's ray, then `ray_colour` consumes the same generator for scattering.
   Jitter stays inside the pixel around the centre mapping `u = column / (width - 1)`,
   `v = row / (height - 1)`; the exact offset formula is A3 detailing's choice within that.
   Averaging: sum `ray_colour` over the samples, divide by `samples`.
3. **Progress (plan-c C3 owns):** the `\r{done}/{height} rows` write plus flush after each row
   (`done = height - row`) and the terminating newline after the loop stay exactly as landed in
   the merged `render`. A3 does not move or remove them.
4. **Gamma (plan-a A1 owns):** the merged `to_byte` keeps gamma-2 (sqrt) per requirement 5;
   plan-c's linear version is superseded at the merge. `to_byte` stays `pub(crate)` and shared
   by `write_ppm` and `png::write_png`, so both formats carry identical corrected bytes.
5. **Scene and ray colour (plan-a owns):** the merged `scene()` is plan-a's (materials, glass
   sphere) and the merged `ray_colour` is plan-a's bounce version taking `&mut Rng`. Plan-c's
   normal-colouring scene and ray colour do not survive.
6. **Output path (plan-c owns):** the merged `main` is plan-c's (`Settings`/`run`/`main`: file
   output as PNG or PPM, usage plus exit 2 on bad input, exit 1 on a write error, stdout clean).
   A3 reintroduces no WIDTH/HEIGHT constants, no stdout PPM and no second `--samples` default.

## What each plan changes, and what each may rely on

- **Plan-a** changes only its side of `render` and its tests: adopt the three-argument
  signature, keep the one seeded generator and the pinned draw order, keep gamma in `to_byte`.
  It may rely on plan-c's landed signature, CLI/settings seam and in-render progress at the
  merge. No Settings/CLI/progress/width-height-constant work happens on plan-a's branch.
- **Plan-c** has no coding phase left. Its resolution phase changes no code on its branch unless
  a branch-local alignment item is found (for example a doc comment on `render` or `to_byte`);
  otherwise it records that the branch already carries plan-c's side of this design. It may rely
  on plan-a's `ray_colour`/generator/gamma arriving at the merge.
- **Release merge:** textual conflicts in `src/main.rs` (modules and imports, constants, scene,
  `ray_colour`, `render`, `to_byte`, `main`, tests) are resolved by the release
  merge-resolution pass per points 1–6 above. Neither resolution phase requires the other
  branch's landed merge. Plan-c's pixel assertions are rechecked by A3's detailing against
  jittered, gamma-corrected output; plan-c's `tests/cli.rs` public-behaviour tests must still
  pass unchanged in kind.
