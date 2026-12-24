### D1467. The native default follows the firmware (flip batch 2)

- **Status:** proposed 2026-12-24 (decided when pull request 1467 is merged)
- **Decided by:** the repo owner, 2026-12-23 and 2026-12-24, relayed by the coordinating session: "pfvr vamos dar o flip de tudo q pudemos para usar o firmware"; "Flips sem os clipes" (no 17-clip guard); "Ligar filtro do firmware"; "entao vamos ir trazendo coisas para o nosso padrao bater com o firmware". The coordinating session added the sample pitch law, the delay time fade (after pull request 1431) and the synth cabinet to the list; no owner sentence names those three.
- **Context:** Flip batch 1 ([D1314](D1314-ported-switches-with-a-firmware-check-on-by-default.md), [D1314a](D1314a-every-verified-switch-is-the-default.md), [D1314b](D1314b-the-remaining-verified-ports-are-the-default.md)) left these off. The glide law and the arpeggiator RANGE law, named for this batch, were already on.
- **Decision:** on by default, each with its own opt-out, all covered by `--legacy-all`:

| Switch | Opt-out | Evidence | Still ASSUMED or open |
|---|---|---|---|
| Sample pitch and zone law | `--legacy-sample-pitch` or `--sample-pitch equal` | 904 of 917 voices within 0.02 cents ([sample-pitch-census](../research/sample-pitch-census.md)) | the hardware segments of D1158 were not measured again |
| Synth units' amp cabinet, with a readable OS update file | `--legacy-synth-cab` | oracle and installed chain ([fx-synth-cabinet](../research/fx-synth-cabinet.md)) | the step from `2F` to `F`, the accelerator kick stand-in |
| Synth cutoff factor 1.0 | `--legacy-synth-filter-law` | LLE ([synth-cutoff-factors-vs-lle](../research/synth-cutoff-factors-vs-lle.md)) | hardware clips worse, 3.36 against 2.18 (D121); Ladder24 level |
| Synth layer pan | `--legacy-synth-layer-pan` | ARM words ([D1400](D1400-synth-layer-pan.md)) | placement ahead of the layer effects |
| Unison start phase | `--legacy-synth-unison-sync` | LLE ([synth-unison-phase](../research/synth-unison-phase.md)) | stage lanes not measured |
| Vibrato law | `--legacy-synth-vibrato-law` | ARM and LLE ([D1311](D1311-synth-vibrato-law.md)) | a public video reads 5 to 7 % less |
| PUMP restart on a key | `--legacy-pump-clock-kbd-restart` | LLE ([D1389](D1389-the-pump-clock-restarts-on-a-key-behind-an-opt-in-switch.md)) | which keys count |
| Delay loop latency | `--legacy-delay-loop-latency` | null against the routine ([D1401](D1401-the-delay-loop-latency-is-an-opt-in-switch.md)) | synth and organ units unchanged |
| Delay time fade | `--legacy-delay-time-fade` | oracle and ARM ([D1431](D1431-delay-time-writes-are-250-ms-apart.md)) | a Master Clock tap is limited the same way |
| Mod 2 unit words | `--legacy-mod2-unit-words` | oracle ([D1305](D1305-mod2-unit-words-are-opt-in.md)) | organ `SPIN` gain not ported |
| Mod 2 at the DSP frame rate | `--legacy-mod2-fw-rate` | stages equal the routines ([D1309](D1309-mod2-fw-rate-is-opt-in.md)) | 36 frames of latency; no recording |
| Compressor call rate | `--legacy-compressor-call-rate` | words and pass count ([D1421](D1421-compressor-call-rate-opt-in.md)) | synth units hold each frame for two samples |

- **Rules:** the compressor call rate acts only together with `eq_comp_rate`. The synth cabinet is silently off without a readable OS update file, and nothing else in this batch reads that file. Layer Init keeps every opt-out.
- **Why:** the owner prefers the firmware behaviour and waived the clip guard.
- **Alternatives:** wait for the hardware clips (rejected by the owner); keep the fitted cutoff factors (rejected by the owner); flip the switches other sessions reported ready during this work (stage Unison, firmware FM, SHAPE waves, piano FX1, organ level chain): not added without the coordinating session asking.
- **Impact:** default renders change. Numbers per switch and the commands for the owner: [flips-to-validate](../research/flips-to-validate.md). Golden `engine`, `synth` and `fx` segments and the plugin hash are re-recorded on Linux. Specs: [synth-engine](../specs/synth-engine.md), [effects-and-routing](../specs/effects-and-routing.md).
