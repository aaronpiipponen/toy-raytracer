# Autonomous decisions

- **A1 single-sample speckle accepted** - The A1 phase's expected-picture line promised no black
  speckles, which one ray per pixel cannot deliver on a diffuse scene. Recorded the speckle as
  expected at A1 (A3's sampling removes it) instead of treating it as a failure. Reason: the
  requirement and plan place sampling in A3; demanding a clean image now would pull A3 forward.
  Undo: re-add "no visible black speckles" to the A1 user-test expectation if the single-sample
  look turns out to matter before A3.
- **A2 cross-plan shape settled against the serial run** - The plan required a coordinator
  settlement with the geometry plan before A2 could be detailed; no other plan runs in this serial
  run. Settled it in the plan text: A2 reads today's outward normal plus the ray direction (the
  plan's own binding rule), and the release adapts `Dielectric` to `front_face` when the geometry
  plan's ray-facing record lands. Reason: the requirement fixes the eventual record shape, but
  pulling face-side scope into plan-a would violate its out-of-scope fence; glass stays correct and
  self-contained now. Undo: if the release instead expects `front_face` to land first, A2's detail
  gains the face-side flag and glass reads it directly.
