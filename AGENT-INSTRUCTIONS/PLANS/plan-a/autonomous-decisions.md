# Autonomous decisions

- **A1 single-sample speckle accepted** - The A1 phase's expected-picture line promised no black
  speckles, which one ray per pixel cannot deliver on a diffuse scene. Recorded the speckle as
  expected at A1 (A3's sampling removes it) instead of treating it as a failure. Reason: the
  requirement and plan place sampling in A3; demanding a clean image now would pull A3 forward.
  Undo: re-add "no visible black speckles" to the A1 user-test expectation if the single-sample
  look turns out to matter before A3.
