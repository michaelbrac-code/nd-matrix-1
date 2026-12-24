# Default flips still to check against the hardware clips

- **Checked:** 2026-12-24, OS v1.66, release build, `NS4_WAVE_TABLES` set.
- **Sources (local, never committed):** factory backup `Nord Stage 4 Factory Restore RevK v1.66.ns4b`, the v1.66 OS update file, `program_sweep` of the branch and of `main` at `07588025` (which holds flip batch 1).
- **Question:** which defaults moved in flip batch 2, how to turn each back, what each moves over the 384 factory programs, and what the owner still has to run.

## 1. Switches

| Change (default now) | Opt-out | Sweep delta | 17 clips |
|---|---|---|---|
| Synth cutoff factor 1.0 on the knob words, no per wave or per type factor | `--legacy-synth-filter-law` | measuring | pending (owner, local) |
| Synth layer pan is heard | `--legacy-synth-layer-pan` | measuring | pending (owner, local) |
| Unison ANALOG voices start in phase | `--legacy-synth-unison-sync` | measuring | pending (owner, local) |
| Firmware vibrato depth, rate and fade | `--legacy-synth-vibrato-law` | measuring | pending (owner, local) |
| PUMP clock restarts on a key with `MasterClockKbdSync` = 2 | `--legacy-pump-clock-kbd-restart` | measuring | pending (owner, local) |
| Delay repeats every `D + 2` frames (piano units) | `--legacy-delay-loop-latency` | measuring | pending (owner, local) |
| Delay time change cross-fades | `--legacy-delay-time-fade` | measuring | pending (owner, local) |
| Synth layers run the synth unit's Mod 2 words | `--legacy-mod2-unit-words` | measuring | pending (owner, local) |
| Mod 2 at the DSP frame rate | `--legacy-mod2-fw-rate` | measuring | pending (owner, local) |
| Compressor steps once per DSP pass, only with `eq_comp_rate` | `--legacy-compressor-call-rate` | measuring | pending (owner, local) |

A sweep delta is the branch default against the branch with that one opt-out: programs whose statistics change, programs whose RMS moves by more than 0.5 dB, and programs whose count of clamped frames changes. A sweep holds four notes and sends no key after release, pedal or tempo change, so it cannot see the PUMP restart or a delay time change.

## 2. All ten together, against `main`

| Check | Value |
|---|---|
| Programs | 384 |
| Branch with all ten opt-outs against `main` | identical statistics in both modes, 384 of 384 |
| RMS moves over 0.5 dB | 91 (59 up, 32 down) |
| RMS moves 3 dB or more | 9 |
| New NaN, Inf, panic or silence | 0 |

Largest moves, default mode:

| Program | RMS | Cause (one opt-out at a time) |
|---|---:|---|
| F/ZigZag Arp J3 | +15.4 dB | Unison start phase (14.2 dB of it): the spread phases nearly cancelled |
| F/Unclocked Pad | -12.1 dB | cutoff factor; it no longer clamps (113 to 0 frames) |
| E/Short Chords | +11.5 dB | Unison start phase (9.7 dB) |
| E/PineScape Synth | -4.8 dB | cutoff factor |
| C/Daft Lead | +4.6 dB | Unison start phase |
| E/Widthh | +4.2 dB | cutoff factor |

Clamped frames that change: Bank F `Necklace Upright` 0 to 115 (Mod 2 at the firmware rate or the synth words, either one alone; RMS +0.7 dB), Bank D `Lush Synth Str` 0 to 6 (cutoff factor), Bank C `Farfisa II` 98 to 121 (compressor call rate), Bank F `Synth Clarinet` 525 to 492, and seven programs by a few frames. No constant was tuned.

## 3. Renders

`ns4 render-patch`, note 60, velocity 100, 2 s, held 1 s. Level of the difference between the default and the one opt-out, relative to the default render:

| Opt-out | Program (factory, Bank A) | RMS opt-out / default | Difference |
|---|---|---|---:|
| `--legacy-synth-filter-law` | 12dB Sweep | -20.1 / -23.7 dB | +4.7 dB |
| `--legacy-synth-layer-pan` | Hybrid Str Whl | -24.0 / -24.3 dB | -11.9 dB |
| `--legacy-synth-unison-sync` | Crunch Synth | -32.9 / -32.7 dB | +1.5 dB |
| `--legacy-synth-vibrato-law` | Believer | -29.4 / -29.4 dB | -37.7 dB |
| `--legacy-delay-loop-latency` | In Stereo Mk I | -28.7 / -28.7 dB | -50.5 dB |
| `--legacy-mod2-unit-words` | Aeon Pad Whl | -20.4 / -20.4 dB | -7.4 dB |
| `--legacy-mod2-fw-rate` | 70s Phase Mk I | -28.5 / -29.0 dB | +2.3 dB |
| `--legacy-compressor-call-rate` | 70s Phase Mk I | -29.0 / -29.0 dB | -18.7 dB |

The delay time fade and the PUMP restart need a time change or a key after release; `fx/fw_delay_fade.rs` and `engine/clock_sync.rs` test them.

## 4. CPU

Seven FX chains with a Mod 2 effect on, 10 s of audio, release, one core, one run (EMPIRICAL, temporary bench, not committed): 4.2 to 5.3 s without either Mod 2 switch, 5.2 to 6.1 s with both. That is at most about 1 % of real time per layer, so both stay.

## 5. The hardware clips (owner, local)

The cutoff factor is known to score worse: 3.36 against 2.18 on 12 clips (D121), accepted by the owner, tracked in bean `ns4-fcg1`. The other switches have no clip run. `ag_synth` takes no `--legacy-*` flag, so the old side is built from `main`:

```bash
V="NEW NORD STAGE 4 - PROGRAMAS PRESETS DEMO (PART A) [_zksT69H30c].webm"
B=".reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b"
export NS4_WAVE_TABLES=/path/to/OS-v1.66-update-file
# old side: main before this batch
git checkout 07588025 && cargo build --release -p nord-core --bin ns4 -p nord-tools --bin ag_synth
uv run python tools/synth_validate.py run --video "$V" --backup "$B" --workdir W_old --ag-dir AG --variants strip+st+tbl --out old.json
# new side: this branch
git checkout claude/flip-batch-2 && cargo build --release -p nord-core --bin ns4 -p nord-tools --bin ag_synth
uv run python tools/synth_validate.py run --video "$V" --backup "$B" --workdir W_new --ag-dir AG --variants strip+st+tbl --out new.json
```

To attribute a clip, add one opt-out to the new side: `"--extra=--legacy-synth-filter-law"`.

## Implications

- The defaults follow the firmware and the LLE. No hardware clip supports or refutes nine of the ten.

## Follow-ups

- Run the clips and record the two means here.
- Find why `Necklace Upright` clamps with Mod 2 at the firmware rate; the level of the firmware on that program was not compared.
