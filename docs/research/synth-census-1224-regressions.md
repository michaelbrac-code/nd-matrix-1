# The synth programs that get further from the LLE with the six switches

- **Checked:** 2026-12-25, `main` at `c1a761a2` (with #1448 and #1525), OS v1.66, release build. PR #1452 merged locally where named.
- **Sources (local, never committed):** as in [synth-census-1224-causes](synth-census-1224-causes.md). Data (numbers and program names only): [synth-census-2026-12-24-regressions.csv](data/synth-census-2026-12-24-regressions.csv).
- **Question:** which switch moves each of these programs away from the LLE, and what is the fault behind it?

Every number is **EMPIRICAL** (one deterministic run against the LLE, the same oracle renders as the causes note). `SW` and the score are as in that note: the worst of level / 3, colour / 4, tail / 10 and width / 10 dB, level being native minus LLE minus 10.7 dB.

## 1. Short answer

1. On current `main`, 11 programs get worse by more than 0.25 with `SW` (effects on), and 68 get better.
2. `--synth-filter-drive` and `--synth-fw-cutoff` move almost all of them. The exceptions: `--synth-stage3` also moves Super Org Punch, and `--synth-lfo-unipolar` moves PineScape Synth and (only when left out) Andromeda. `--synth-fw-fm` and `--synth-unison-sync` change none of the 11.
3. No switch is shown to be at fault. In most of the 11 the default render is already too loud or has a wrong wave, and the switch adds about 2 dB.
4. No code and no default changes here.

## 2. The eleven, effects on

Score, with level dB / colour dB in brackets. Columns: default, `SW`, `SW` plus the fix named.

| Program | Default | `SW` | Moved by | Cause under it | With the fix |
|---|---|---|---|---|---|
| Super Org Punch (D) | 4.60 (-1.4/18.4) | 5.78 (4.8/23.1) | cutoff or stage 3 | SUPER 2..4 wavetable | #1452: 0.95 (-2.1/3.8) |
| Dance Lead (C) | 3.92 (3.0/15.7) | 4.28 (2.9/17.1) | cutoff | SUPER 2..4 wavetable | #1452: 2.00 (-2.1/8.0) |
| Cut Trough Lead (E) | 2.67 (8.0/2.8) | 3.43 (10.3/3.5) | drive | oscillator level row | `--synth-p oracle`: 0.88 |
| Square Shape Pad (E) | 3.23 (9.7/4.4) | 3.77 (11.3/6.7) | drive | oscillator level row | `--synth-p oracle`: 1.68 |
| Modern Descender (E) | 1.10 (3.3/3.1) | 1.63 (4.9/4.0) | drive | oscillator level row | `--synth-p oracle`: 0.97 |
| Allround Lead (C) | 0.67 (2.0/1.7) | 1.30 (3.9/2.9) | drive | oscillator level row | `--synth-p oracle`: 1.03 |
| Hera Pad Whl (D) | 1.37 (4.1/5.2) | 1.67 (5.0/1.5) | cutoff | oscillator level row | `--synth-p oracle`: 1.00 |
| Paisley Synth (C) | 1.00 (3.0/3.1) | 1.70 (5.1/3.1) | drive | MULTI level row | `--synth-p verified`: 0.80 |
| PineScape Synth (E) | 2.05 (-2.2/8.2) | 2.73 (-4.6/10.9) | drive (cutoff and LFO partly offset) | not diagnosed | none |
| Analog PWM (F) | 1.60 (4.8/2.3) | 1.87 (5.6/2.4) | drive | not diagnosed | none |
| Andromeda (C) | 0.72 (1.9/2.9) | 1.00 (2.6/4.0) | drive, cutoff | not diagnosed | none |

## 3. The level rows

Filter off on **both** sides (`--ablate filter`), `SW`, effects off. The default P rows are the fitted built-in table.

| Program | Level dB, default rows | Level dB, `--synth-p verified` |
|---|---:|---:|
| Allround Lead | +7.9 | -0.0 |
| Paisley Synth | +7.3 | -0.2 |
| Modern Descender | +8.1 | +0.2 |
| Square Shape Pad | +11.9 | +3.9 |
| Cut Trough Lead | +11.4 | +11.4 (`oracle` rows: +3.4) |

The fitted rows were set against hardware clips while the native filter was quieter than the LLE's (D194, D201). With the filter out of the path the excess shows in full. This is a fitted constant, not a switch fault. It is not retuned here.

## 4. All 116 synth-only programs

Run with `NS4_WAVE_TABLES` set (the OS update file), which #1452 needs, so the default row differs a little from the causes note. `oracle` is `--synth-p oracle`.

| Set | Effects | Median abs level dB | Score at most 1 | Under 3 | 6 or more | Closer / further than default |
|---|---|---:|---:|---:|---:|---|
| default | on | 3.9 | 10 | 76 | 8 | |
| `SW` | on | 2.9 | 30 | 99 | 1 | 68 / 13 |
| `SW` + `oracle` | on | 2.4 | 34 | 102 | 1 | 75 / 10 |
| `SW` + #1452 | on | 2.8 | 31 | 101 | 1 | 70 / 11 |
| `SW` + #1452 + `oracle` | on | 2.3 | 35 | 104 | 1 | 77 / 8 |
| default | off | 3.8 | 7 | 71 | 8 | |
| `SW` + #1452 + `oracle` | off | 2.1 | 46 | 105 | 0 | 76 / 6 |

The last set still has 8 programs further than the default with effects on: 5th Poly Arp, Burning Lead, Andromeda, PWM and Noise, Analog Creature, Paisley Synth, PineScape Synth, Allround Lead. 5th Poly Arp, Burning Lead, PWM and Noise and Analog Creature are not diagnosed here.

## Implications

- #1452 closes the two large regressions.
- A default flip of drive or cutoff should go with the level rows, not alone: the fitted rows and the quiet filter offset each other.
- Adding `--synth-p verified` to `SW` over all 115 programs (filter on, no `NS4_WAVE_TABLES`) moves 12 closer and 24 further, so the verified words alone are not the whole level path. No flip follows from this note.

## Follow-ups

- PineScape Synth (resonance 1.0, Drive 1.0, three layers): ablate per layer.
- Find the level between the verified words and the LLE for the rows where `oracle` and `verified` differ.
- The four programs of section 4 that are not diagnosed.
