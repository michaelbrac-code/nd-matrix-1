# Default flips still to check against the hardware clips

- **Checked:** 2026-12-24, OS v1.66, release build, `NS4_WAVE_TABLES` set.
- **Sources (local, never committed):** factory backup `Nord Stage 4 Factory Restore RevK v1.66.ns4b`, the v1.66 OS update file, `program_sweep` of the branch and of `main` at `26fe54b6` (which holds flip batch 1).
- **Question:** which defaults moved in flip batch 2, how to turn each back, what each moves over the 384 factory programs, and what the owner still has to run.

## 1. Switches

| Change (default now) | Opt-out | Sweep delta | 17 clips |
|---|---|---|---|
| `SAMPLES` pitch, zone, glide, Legato and Unison follow the firmware. **Check this one first:** the hardware segments of D1158 (9 programs) were not measured again | `--legacy-sample-pitch` | 110 change; 22 over 0.5 dB, 5 of 3 dB or more (largest +5.2, E/Wind Section 2) | pending (owner, local) |
| Synth units' amp cabinet, with a readable OS update file. **Raises synth layers with an amp by about 6 dB.** The accelerator kick is a stand-in, the `2F` to `F` step is ASSUMED, no recording | `--legacy-synth-cab` | 7 change; 6 over 0.5 dB, 5 of 3 dB or more (largest +5.9, E/J3 Soul Lead) | pending (owner, local) |
| Synth cutoff factor 1.0 on the knob words, no per wave or per type factor | `--legacy-synth-filter-law` | 191 change; 66 over 0.5 dB, 5 of 3 dB or more (largest -12.3, F/Unclocked Pad); clamp: 3 programs | pending (owner, local) |
| Synth layer pan is heard | `--legacy-synth-layer-pan` | 32 change; 2 over 0.5 dB (largest -0.8) | pending (owner, local) |
| Unison ANALOG voices start in phase | `--legacy-synth-unison-sync` | 25 change; 11 over 0.5 dB, 5 of 3 dB or more (largest +14.2, F/ZigZag Arp J3) | pending (owner, local) |
| Firmware vibrato depth, rate and fade | `--legacy-synth-vibrato-law` | 40 change; none over 0.5 dB; clamp: F/Synth Clarinet 525 to 492 | pending (owner, local) |
| PUMP clock restarts on a key with `MasterClockKbdSync` = 2 | `--legacy-pump-clock-kbd-restart` | 0 (the sweep cannot see it) | pending (owner, local) |
| Delay repeats every `D + 2` frames (piano units) | `--legacy-delay-loop-latency` | 41 change; none over 0.5 dB; clamp: Patch Fields 103 to 101 | pending (owner, local) |
| Delay time change cross-fades | `--legacy-delay-time-fade` | 0 (the sweep cannot see it) | pending (owner, local) |
| Synth layers run the synth unit's Mod 2 words | `--legacy-mod2-unit-words` | 101 change; none over 0.5 dB; clamp: 2 programs | pending (owner, local) |
| Mod 2 at the DSP frame rate | `--legacy-mod2-fw-rate` | 69 change; 5 over 0.5 dB (largest +1.2, D/CP Chorus Grand); clamp: 1 program | pending (owner, local) |
| Compressor steps once per DSP pass, only with `eq_comp_rate` | `--legacy-compressor-call-rate` | 376 change (mostly small); 18 over 0.5 dB (largest +0.9); clamp: 10 programs | pending (owner, local) |

A sweep delta is the branch default against the branch with that one opt-out, default mode: programs whose statistics change, programs whose RMS moves by more than 0.5 dB or by 3 dB or more, and programs whose count of clamped frames changes. A sweep holds four notes and sends no key after release, pedal or tempo change, so it cannot see the PUMP restart or a delay time change.

The sweeps ran on the branch with `main` at `26fe54b6` merged, against that `main`. Later merges of `main` were not swept.

## 2. All twelve together, against `main`

| Check | Value |
|---|---|
| Programs | 384 |
| Branch with all twelve opt-outs against `main` | identical statistics in both modes, 384 of 384 |
| Programs whose statistics change | 384 |
| RMS moves over 0.5 dB | 116 |
| RMS moves 3 dB or more | 18 |
| New NaN, Inf, panic or silence | 0 |

The largest move is Bank F `ZigZag Arp J3`, +15.4 dB, mostly the Unison start phase (14.2 dB): the spread phases nearly cancelled.

Clamped frames that change: Bank F `Necklace Upright` 0 to 115 (the two Mod 2 switches, and the compressor call rate adds 17), Bank F `Unclocked Pad` 113 to 0 (cutoff factor), Bank C `Farfisa II` 98 to 121 (compressor call rate), Bank D `Lush Synth Str` 0 to 6, Bank F `Synth Clarinet` 525 to 492, and six programs by a few frames. With `--firmware-all --firmware-routing` (the sweep's second mode, found in review) Vox Inna-Gadda goes 392 to 629, Vox Like Me 156 to 207 and Vox Im Down 117 to 145. No constant was tuned.

## 3. Renders

`ns4 render-patch`, note 60, velocity 100, 2 s, held 1 s. Level of the difference between the default and the one opt-out, relative to the default render:

| Opt-out | Program (factory, Bank A) | RMS opt-out / default | Difference |
|---|---|---|---:|
| `--legacy-synth-cab` | E/J3 Soul Lead (not Bank A) | -39.0 / -32.8 dB | -5.7 dB |
| `--legacy-synth-filter-law` | 12dB Sweep | -20.1 / -23.7 dB | +4.7 dB |
| `--legacy-synth-layer-pan` | Hybrid Str Whl | -24.0 / -24.3 dB | -11.9 dB |
| `--legacy-synth-unison-sync` | Crunch Synth | -32.9 / -32.7 dB | +1.5 dB |
| `--legacy-synth-vibrato-law` | Believer | -29.4 / -29.4 dB | -37.7 dB |
| `--legacy-delay-loop-latency` | In Stereo Mk I | -28.7 / -28.7 dB | -50.5 dB |
| `--legacy-mod2-unit-words` | Aeon Pad Whl | -20.4 / -20.4 dB | -7.4 dB |
| `--legacy-mod2-fw-rate` | 70s Phase Mk I | -28.5 / -29.0 dB | +2.3 dB |
| `--legacy-compressor-call-rate` | 70s Phase Mk I | -29.0 / -29.0 dB | -18.7 dB |

`render-patch` gave no render for the sample pitch law, so it has the sweep row only. The delay time fade and the PUMP restart need a time change or a key after release; `fx/fw_delay_fade.rs` and `engine/clock_sync.rs` test them.

## 4. CPU

Seven FX chains with a Mod 2 effect on, 10 s of audio, release, one core, one run (EMPIRICAL, temporary bench, not committed): 4.2 to 5.3 s without either Mod 2 switch, 5.2 to 6.1 s with both. That is at most about 1 % of real time per layer, so both stay. The synth cabinet costs nothing measurable: it has the tap count of the organ cabinet (three synth chains, 1.44 to 1.47 s with it on or off).

## 5. The hardware clips (owner, local)

Start with the sample pitch law: its D1158 hardware segments predate the current law. The cutoff factor is known to score worse: 3.36 against 2.18 on 12 clips (D121), accepted by the owner, tracked in bean `ns4-fcg1`. The synth cabinet raises layers with an amp. The other switches have no clip run. `ag_synth` takes no `--legacy-*` flag, so the old side is built from `main`:

```bash
V="NEW NORD STAGE 4 - PROGRAMAS PRESETS DEMO (PART A) [_zksT69H30c].webm"
B=".reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b"
export NS4_WAVE_TABLES=/path/to/OS-v1.66-update-file
# old side: main before this batch
git checkout 26fe54b6 && cargo build --release -p nord-core --bin ns4 -p nord-tools --bin ag_synth
uv run python tools/synth_validate.py run --video "$V" --backup "$B" --workdir W_old --ag-dir AG --variants strip+st+tbl --out old.json
# new side: this branch
git checkout claude/flip-batch-2 && cargo build --release -p nord-core --bin ns4 -p nord-tools --bin ag_synth
uv run python tools/synth_validate.py run --video "$V" --backup "$B" --workdir W_new --ag-dir AG --variants strip+st+tbl --out new.json
```

To attribute a clip, add one opt-out to the new side: `"--extra=--legacy-synth-filter-law"`.

## 6. Flip batch 1 (#1314)

These shipped without this list. A sweep delta per switch was not measured; the pull request gives it per set: against `main` `16bfdf1c` all 384 programs change, 122 by more than 0.5 dB; the D1314b set alone moves 62 by more than 0.5 dB. The exact local command is the one of section 5 with the row's opt-out as `--extra=`; a switch whose opt-out takes a value (`off`) needs one `--extra=` for the flag and one for the value.

| Set | Change (default now) | Opt-out | Sweep delta | 17 clips |
|---|---|---|---|---|
| D1314a | Ping-pong send matrix, digital delay only | `--legacy-delay-ping-pong` | per set only | pending (owner, local) |
| D1314a | PUMP clock word | `--legacy-pump-clock-law` | per set only | pending (owner, local) |
| D1314a | Delay swing divisions | `--legacy-delay-swing` | per set only | pending (owner, local) |
| D1314a | Amp EQ and compressor at the DSP frame rate | `--legacy-eq-comp-rate` | per set only | pending (owner, local) |
| D1314a | Mod 1 rate Morph | `--legacy-mod1-rate-morph` | per set only | pending (owner, local) |
| D1314a | B3 percussion dry gain 0.7 | `--b3-percussion-gain off` | per set only | pending (owner, local) |
| D1314a | B3 percussion envelope and levels | `--b3-percussion-envelope off` | per set only | pending (owner, local) |
| D1314a | Vox vibrato from the Vox type | `--vox-vibrato-program off` | per set only | pending (owner, local) |
| D1314a | Unison loudness of one voice | `--legacy-synth-unison-weights` | per set only | pending (owner, local) |
| D1314a | Settled envelope rate tables | `--legacy-synth-settled-rates` | per set only | pending (owner, local) |
| D1314a | Cutoff knob words | `--legacy-synth-knob-words` | per set only | pending (owner, local) |
| D1314a | Arpeggiator RANGE law | `--legacy-synth-arp-range-law` | per set only | pending (owner, local) |
| D1314a | Amp EQ words from the ARM's laws | `--legacy-eq-word-laws` | per set only | pending (owner, local) |
| D1314a | Spring reverb colour words | `--legacy-spring-color` | per set only | pending (owner, local) |
| D1314a | B3 percussion key weights, with a readable OS update file | `--b3-percussion-weights off` | per set only | pending (owner, local) |
| D1314 | Mod 1 / Mod 2 call rate (D1215) | `--legacy-mod-call-rate` | per set only | pending (owner, local) |
| D1314 | Delay feedback filter rate | `--legacy-delay-fb-rate` | per set only | pending (owner, local) |
| D1314 | Synth Amp EQ routine (D1179) | `--legacy-eq-unit-calls` | per set only | pending (owner, local) |
| D1314 | Synth glide law | `--legacy-glide-law` | per set only | pending (owner, local) |
| D1314 | Arp accent law | `--legacy-arp-accent-law` | per set only | pending (owner, local) |
| D1314 | Fixed Osc Ctrl on WAVE / PURE pulses | `--legacy-fixed-osc-ctrl` | per set only | pending (owner, local) |
| D1314 | Vox key queue (D1104) | `--legacy-vox-key-queue` | per set only | pending (owner, local) |
| D1314 | Synth sustain pedal (SUSTPED) | `--legacy-synth-sustain-pedal` | per set only | pending (owner, local) |
| D1314 | Compressor Fast words (D362) | `--legacy-compressor-response` | per set only | pending (owner, local) |
| D1314b | Organ Octave Shift limit by key zone | `--legacy-organ-octave-limit` | per set only | pending (owner, local) |
| D1314b | Piano Octave Shift limit by key zone | `--legacy-piano-octave-limit` | per set only | pending (owner, local) |
| D1314b | `Pipe2` wave, with a readable OS update file | `--legacy-pipe2-wave` or `--pipe2-wave off` | per set only | pending (owner, local) |
| D1314b | `.npno` stream edge taps and the start position of -4 | `--legacy-piano-stream-edges` | per set only | pending (owner, local) |
| D1314b | Firmware Osc Ctrl law | `--legacy-synth-fw-osc-ctrl` | per set only | pending (owner, local) |
| D1314b | Osc Env velocity on Osc Ctrl | `--legacy-synth-osc-ctrl-env-velocity` | per set only | pending (owner, local) |
| D1314b | Mono priority Off returns by press order | `--legacy-synth-mono-return-law` | per set only | pending (owner, local) |
| D1314b | Sample tail filter | `--legacy-sample-deemphasis` | per set only | pending (owner, local) |
| D1314b | Compressor second detector at the image's 0.0 | `--legacy-compressor-limiter` | per set only | pending (owner, local) |
| D1314b | Flanger and Vibe variation words | `--legacy-mod2-variation-words` | per set only | pending (owner, local) |
| D1314b | Mod 1 follows the Master Clock | `--legacy-mod1-clock` | per set only | pending (owner, local) |

## Implications

- The defaults follow the firmware and the LLE. Of the twelve, only the cutoff factor and the sample pitch law have had hardware clips scored, the latter before its current form.

## Follow-ups

- Run the clips and record the two means here.
- Find why `Necklace Upright` clamps with Mod 2 at the firmware rate; the level of the firmware on that program was not compared.

## Not flipped, for the owner to decide

| Switch | What it does | Why it is still off |
|---|---|---|
| `--firmware-piano-harpsichord-touch` | `French Harpsi` +3.4 dB, `Continuo` +0.02 dB, `Forlorn Whl` unchanged | Two unverified parts shape the sound ([D1496](../decisions/D1496-harpsichord-touch-stays-opt-in.md)) |
