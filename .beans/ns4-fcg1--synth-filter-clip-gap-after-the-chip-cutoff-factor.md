---
# ns4-fcg1
title: 'Synth filter: hardware clip gap after the chip cutoff factor became the default'
status: todo
type: task
priority: high
created_at: 2026-12-24T03:00:00Z
updated_at: 2026-12-24T03:00:00Z
---

## Context
Flip batch 2 makes the cutoff factor 1.0 the default, as the chip applies it (LLE). On the 12 committed hardware clips the fitted factors score 2.18 and one factor of 1.015 scores 3.36 (D121, lower is better). The owner accepted that on 2026-12-23. The gap is not explained.

## Higher Goal
The native core matches the firmware and the instrument at the same time.

## Acceptance Criteria
- [ ] Run the 17 clips on the owner's computer with and without `--legacy-synth-filter-law`
- [ ] Find which clips carry the gap and why (cutoff, envelope, oscillator level or Ladder24 level against resonance)
- [ ] Port what the firmware does that explains it, or record why the clips differ from the chip

## Out of Scope
Fitting new per type factors.

## Summary of Changes
None yet.
