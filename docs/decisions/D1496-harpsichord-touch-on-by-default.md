### D1496. The harpsichord touch is on by default (flip batch 3)

- **Status:** proposed 2026-12-24 (decided when pull request 1496 is merged)
- **Decided by:** the repo owner asked to keep flipping ("Start both new PRs"; relayed by the coordinating session: "pode distribuir o que sobrar sem dono e ir flipando").
- **Context:** [D1403](D1403-muted-extra-voice-and-harpsichord-x-are-opt-in.md) ported the ARM's `X >> 2` for class 7 sounds as an opt-in. An audit of every switch still off found no other that passes the rule of [D1314a](D1314a-every-verified-switch-is-the-default.md).
- **Decision:** `--firmware-piano-harpsichord-touch` is on by default; `--legacy-piano-harpsichord-touch` opts out and `--legacy-all` covers it.
- **Why:** the native law with the shift equals the ARM's word for the probed harpsichords ([piano-sound-level](../research/piano-sound-level.md)).
- **Alternatives:** wait until the link to the class 7 flag is traced; flip the muted extra voice with it (rejected: the pedal-down case would play the wrong stroke).
- **Impact:** the three factory harpsichord programs change. ASSUMED: the firmware takes the flag from class 7 (all three factory harpsichords checked). At velocity 100 the shift makes the voice about 4.4 dB louder; the default key-up sample follows the voice and gets louder too, while the firmware's key-up level is not shifted. `program_sweep` on the three programs (v1.66): French Harpsi +3.4 dB, Continuo +0.02 dB, Forlorn Whl unchanged, no clamped frame.
