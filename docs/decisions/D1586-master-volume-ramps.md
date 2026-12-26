### D1586. The master volume moves through the firmware's smoother

- **Status:** proposed (decided when the pull request is merged)
- **Decided by:** repo owner ("pode ir dando flip no q for validado contra firmware"), applied by the agent
- **Context:** the engine applied the volume pedal / MIDI Volume gain as one instant step, the second largest cause in the click sweep ([click-detector](../research/click-detector.md)). The firmware master stage smooths its level word ([master-stage-clamp](../research/master-stage-clamp.md) s8).
- **Decision:** `engine/volume_smooth.rs` runs that one-pole (0.005 per DSP pass, rescaled to the engine rate). Default on; `--legacy-master-volume-step` and `--legacy-all` step the gain as before.
- **Why:** the law is read from the DSP code and matches the oracle. A constant volume renders bit for bit as before.
- **Alternatives:** a 5 ms linear ramp (rejected: `ASSUMED`); leave the step (rejected: not what the firmware does, and it clicks).
- **Impact:** default renders with a moving volume differ for some tens of milliseconds after a change. `params` click ratchet 8 to 4. The engine still applies the volume ahead of its master compressor; the firmware applies it in the master stage (unchanged by this).
