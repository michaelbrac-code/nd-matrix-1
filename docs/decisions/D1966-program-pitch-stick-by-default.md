### D1966. A loaded program applies its pitch stick as the firmware does

- **Status:** proposed
- **Decided by:** agent, from the task of bean `ns4-fg06`, under the standing approval of flips validated against the firmware quoted in [orchestration-notes](../research/orchestration-notes-2026-12.md); the merge decides.
- **Context:** Programs store pitch stick switches and Synth bend ranges, ignored unless `--program-performance` was set, because the stick behaviour had not been compared with the firmware (D1678). An ARM run ([program-performance](../research/program-performance.md) s5) now compares it, and finds that the Synth bend is curved above 2 semitones and that `-12` / `-24` are downward ranges, not an inverted stick.
- **Decision:** `program_performance` is on by default. The Synth layers bend by `min(R, 2) |x| + max(R - 2, 0) x^2` semitones per side (`engine/pstick.rs`). `--legacy-program-performance` and `--legacy-synth-pstick-law` opt out (both in `--legacy-all`).
- **Why:** The switch off and all ten ranges equal the words the ARM sends (`VERIFIED`, ARM run, not hardware), max 0.001 semitone.
- **Alternatives:** Flip the program switches and keep the linear law (rejected: a `-12` program would dive an octave on an upward push). Keep opt-in (rejected: the census counts 21 synth and 14 piano programs).
- **Impact:** Only renders with the stick moved change. D22 guard: `render_hash` output byte-identical to `main`; the 17 clips were not rerun (not available, and they do not move the stick). A program load now sets the PSTICK switches and ranges over panel settings, as it recalls every other setting.
