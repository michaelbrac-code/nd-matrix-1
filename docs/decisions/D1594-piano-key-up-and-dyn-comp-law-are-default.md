### D1594. The firmware key-up level and Dyn Comp law are the piano default

- **Status:** proposed 2026-12-26 (decided when pull request 1594 is merged).
- **Decided by:** not decided; the merge decides. The task was to flip what is validated against the firmware or the LLE. That the owner approved such flips was relayed by the coordinating session.
- **Context:** Row 4 of the audio list: the piano tail was more than 10 dB from the LLE on most piano-only programs, and Dyn Comp played an invented power law and compressor ([piano-release-flips](../research/piano-release-flips.md)).
- **Decision:** Make `--piano-keyup-fw` and the Dyn Comp law default, with `--legacy-piano-keyup` and `--legacy-piano-dyn-comp-law` (both in `--legacy-all`). Under the law the key-up takes the ARM's Dyn Comp term, and a harpsichord takes the law only with its `X >> 2` shift.
- **Why:** The words match the ARM, and against the LLE the tail over 10 dB goes from 59 to 5 of 79 programs.
- **Alternatives:** Keep both opt-in (rejected: they are validated). Also flip release time, shaped release, Soft Release or Unison (rejected: not validated). Hold the key-up until no program clamps (rejected: the clamp is engine headroom after effects).
- **Impact:** 142 of 384 factory programs change, 4 by 3 dB or more. Five effect programs clamp up to 19 more samples. No hardware recording was compared.
