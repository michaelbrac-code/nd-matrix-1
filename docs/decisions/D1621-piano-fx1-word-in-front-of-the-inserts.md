### D1621. The piano FX1 bus word is in front of the insert effects

- **Status:** proposed 2026-12-26 (accepted when pull request 1621 is merged)
- **Decided by:** pending, the repo owner.
- **Context:** [D1486](D1486-piano-and-organ-level-as-the-firmware-sets-them.md) applies the piano bus word (2.85) next to the layer fader, behind the layer's rack (`ASSUMED` there). The insert effects then hear the piano about 9 dB under the firmware's level. On factory programs with a compressor or amp the wet render was 4 to 8 dB over the LLE (`Bounce Clav` 4 dB under), while clean pianos matched it.
- **Decision:** the word multiplies the rack input. The mix no longer applies it, and the delay bus scale no longer adds it ahead of the delay.
- **Why:** firmware FX core 1 has 1.14 of the word before the inserts and 2.5 behind the delay, and the master word with the DAC doubling behind that come to 0.93 ([fx-delay-bus-and-colour](../research/fx-delay-bus-and-colour.md) s2). So an insert stage reads close to the output level, which the whole word in front gives to within 1 dB. No value is fitted.
- **Alternatives:** split the word around the delay (needs a second gain inside the rack, under 1 dB of effect); keep the placement (wrong by 4 to 8 dB on the programs below).
- **Impact:** changes default renders of piano layers with a non linear effect. Dry and reverb only pianos render as before. `--legacy-piano-fx1` is unchanged.

`lle_engine_run --fx-routing firmware --smp-gates`, note 60, velocity 100, effects on, held RMS native minus LLE, less the 6.02 dB DAC doubling (EMPIRICAL, one run; the gate write is a stand-in, [lle-mixed-program-piano](../research/lle-mixed-program-piano.md)):

| Program | Before this change | After | With `--legacy-piano-fx1` |
|---|---:|---:|---:|
| `Snappy D6` | +4.0 | -0.5 | -0.2 |
| `Bounce Clav` | -3.8 | +0.7 | +0.6 |
| `24 Frames J3` | +7.1 | +0.3 | +1.1 |
| `Fan Club Piano` | +8.1 | +1.3 | +2.4 |
| `LoFi Piano` | +8.1 | +1.6 | +2.4 |
| `Distorted Whl II` | +6.1 | +0.9 | +1.3 |
| `Astoria Grand` (reverb only) | +0.4 | +0.4 | +7.4 |
