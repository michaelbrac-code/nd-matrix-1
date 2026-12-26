# The synth voice pool of the ARM

- **Checked:** 2026-12-23, OS v1.66.
- **Sources (local, never committed):** the ARM images, the EEPROM and factory programs "Smooth Lead" (layer A forced to Poly), "12dB Sweep" and "Aeon Pad Whl" (layers A, B and C); `tools/arm_voice_pool.py`.
- **Question:** how many voices does a synth layer get, how do layers A, B and C share them, and which note is cut when none is free (audit G21)?

## 1. Result

| Item | Finding | Tag |
|---|---|---|
| Pool | 48 voices, 16 on each of three DSP targets (PNO core 2, ORG cores 1 and 2 in the harness naming). One layer alone can use all 48 | VERIFIED (run) |
| Layers | A, B and C draw from the same 48; each sounding layer of a note takes one voice | VERIFIED (run, three-layer programs) |
| Unison | takes no extra voice (programs with Unison 3 still give one voice per layer) | VERIFIED (run) |
| Free voice | a voice never used is taken before any released one; striking a key again takes a new voice | VERIFIED (run, `restrike`) |
| No free voice | the **released** voice with the oldest note-on, whatever the order of the releases | VERIFIED (run, `released-90-40`, `released-40-90`) |
| All held | the oldest note-on, whatever its pitch or layer | VERIFIED (run, `descending`, `oldest`, `layers`) |
| Taking a voice | the ARM sends key status `0x0c` for the old note, then `0x0b` for the new one, to the same voice (`0x2c`, `0x4c` on layers B and C) | VERIFIED (run) |
| Fade of a cut voice | what the DSP does with `0x0c` | not traced |
| Finished voices | the harness has no DSP, so it cannot show whether a voice whose envelope ended is reported free | not settled |

## 2. The engine

Default since [D__PR__](../decisions/D__PR__-synth-voice-pool-on-by-default.md); `--legacy-synth-voice-pool` restores the last column.

| | Default | Legacy |
|---|---|---|
| Voices | 48 shared (`synth/voice_pool.rs`, `engine/voice_pool.rs`) | 16 per layer |
| Same key again (polyphonic layer) | new voice; arpeggiator steps reuse theirs | reuses its voice |
| Cut voice | released before held, then oldest note-on | quietest amp envelope |

ASSUMED in the port: a voice whose envelope has ended is free; a cut voice stops without a fade (the legacy path assumes both too); notes held by a pedal count as held; arpeggiator steps reuse the voice of the same note; direct (multitimbral) notes beyond the limit are cut at the next block, engine notes at once, and the voices an arpeggio step starts (the chord in Poly, else one) one frame after it (the range renders frame by frame while a step could pass the pool, so the output does not depend on the block length). Ages are audio frames: host notes of one frame in call order, then arpeggiator notes, ties by layer, so renders do not depend on the worker threads.

## 2.1 Full machine and sample layers (2026-12-26)

Full emulated machine (`lle_golden`, `NS4_LLE_SYNTH_TAP=1`, `NS4_LLE_KEYS`), "Smooth Lead" with layer A forced to Poly; the key words are read from the posts of `pno2` and `org2` (`org1` is in no scenario).

| Run | Key words | Status |
|---|---|---|
| Key 60 struck three times with releases (`pno-key`) | voices 0, 1, 2; `0x08` on each at its key-up | VERIFIED (run) |
| 52 keys held, 24 upwards (`pno-key`) | `pno2` voices 0..15 take keys 24..39; keys 72..75 (notes 49 to 52) send `0x0c` for keys 24..27 and `0x0b` to the same voices 0..3 | VERIFIED (run) |
| The same (`org-key`) | `org2` voices 0..15 take keys 56..71, so one layer holds 48 | VERIFIED (run) |

ARM runs of the order sequences with factory "Grand Strings" (a sample layer, forced to Poly): a new voice per strike, released voices taken before older held ones, then the oldest. "Hot Brass" (three layers): one voice per sounding layer and strike. VERIFIED (run).

## 3. Reproduce

```bash
C=target/fw_unpacked
```

```bash
uv run --with unicorn python tools/arm_voice_pool.py $C/bank0_CODE.bin $C/bank0_SRAM.bin --eeprom target/oled/eeprom.bin --program "target/programs/Program/Bank A/Smooth Lead.ns4p"
```

```bash
uv run --with unicorn python tools/arm_voice_pool.py $C/bank0_CODE.bin $C/bank0_SRAM.bin --eeprom target/oled/eeprom.bin --program "target/programs/Program/Bank A/12dB Sweep.ns4p" --as-is
```

## Implications

The legacy path cuts earlier than the hardware as soon as one layer needs more than 16 voices, and drops the release tail a second strike of a key should leave sounding.

## Follow-ups

- The DSP's handling of `0x0c`, and any voice-finished report back to the ARM.
- Stealing with notes held by sustain or sostenuto, KB Hold and the arpeggiator was not run.
