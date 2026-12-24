---
# ns4-9xuk
title: 'Synth audit G26: SAMPLES loops: loop points and crossfade unverified, no release samples'
status: todo
type: task
priority: low
created_at: 2026-11-28T20:30:00Z
updated_at: 2026-12-24T00:00:00Z
parent: ns4-lle1
---

## Context
Gap G26 of the fast synth engine audit ([synth-fast-engine-audit](../docs/research/synth-fast-engine-audit.md), bean `ns4-3hga`): SAMPLES loops: loop points and crossfade unverified, no release samples. Rank 15 of 34: 97 factory programs, 160 sounding layers, audibility 2 of 5, score 194.

Now: Loop end = stroke end, no cross-fade for `.nsmp4` (`sample_osc.rs:61-110`, `synth_sample.rs:129,140`), no release sample code ([synth-sample-kernel-rule](../docs/research/synth-sample-kernel-rule.md) s4).

Why this audibility: 160 sample layers loop; wrong loop points or no cross-fade would be heard as a click or a timbre change in the sustain; unverified rather than known wrong.

## Higher Goal
Make the fast synth engine sound like the firmware on the factory programs that use this parameter, with the LLE (ARM0 + SHARC) as the reference once SY1SY2 and SMP are driven offline (epic `ns4-lle1`).

## Acceptance Criteria
- [x] Spec or firmware fact found and recorded in `docs/research/` with Checked, Sources, Question, Implications, Follow-ups: The loop words the SY reads and the release behaviour of a looped sample.
- [ ] LLE trace taken (or recorded as not needed): SMP / SY trace of a 6 s held looped sample: read pointer wrap and any cross-fade. Not taken: only the words sent at note on and release were traced (6,000 ticks, release 600 ticks after note on), and the LLE audio ring never loops ([sample-pitch-census](../docs/research/sample-pitch-census.md) section 6).
- [x] Hardware recording compared (or recorded as not available): A held looped sample, 6 s, spectrogram.
- [ ] Engine change with a unit test that fails without it and provenance tags (VERIFIED / EMPIRICAL / ASSUMED) on every new constant: Honour the traced loop and release rules.
- [ ] `docs/specs/synth-engine.md` and the audit table updated in the same commit; `python tools/check_tests.py` and the checks of `AGENTS.md` pass

## Out of Scope
Any other gap of the audit; flipping a default without owner approval and a hardware or oracle comparison; committing firmware bytes, bank data or recordings (D20, D128).

## Summary of Changes
None yet: audit entry only. Related: `ns4-hdqg`.

(2026-12-23: sample layers in progress in a parallel session; text not re-audited.)

2026-12-24: release traced in the LLE: it sends the SY nothing new, so the engine keeps looping through release (inferred, the wrap itself was not observed), and the factory bank has no release samples ([synth-sample-loop-words](../docs/research/synth-sample-loop-words.md) section 6). No hardware recording is available. Still open: the loop decay rate (OQ96) and any mixing across the loop seam in the SY code.
