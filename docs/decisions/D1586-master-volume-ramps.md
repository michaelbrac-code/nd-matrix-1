### D1586. The master volume ramps instead of stepping

- **Status:** proposed (decided when the pull request is merged)
- **Decided by:** agent
- **Context:** the volume pedal / MIDI Volume gain was applied as one instant step. It is the second largest cause in the click sweep ([click-detector](../research/click-detector.md)), and it made the `params` ratchet rise by one finding with the firmware compressor call rate on.
- **Decision:** slew the applied gain, 5 ms for a full scale change (`engine/volume_ramp.rs`). No opt-out.
- **Why:** a constant volume renders bit for bit as before, so no sound design or parity result moves. Only a change of the volume is smoothed.
- **Alternatives:** raise the click baseline (rejected: it only goes down); leave the step (rejected: an audible click).
- **Impact:** default renders with a moving volume differ during the 5 ms after each change. The length is `ASSUMED`; the firmware smoothing is not traced. `params` ratchet 8 to 5.
