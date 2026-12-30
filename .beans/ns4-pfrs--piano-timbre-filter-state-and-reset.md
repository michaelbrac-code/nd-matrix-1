---
# ns4-pfrs
title: 'Piano timbre filter: state while off, plugin reset and headless self-test'
status: todo
type: task
priority: low
created_at: 2026-12-30T15:30:00Z
updated_at: 2026-12-30T15:30:00Z
---

## Context
Left over from PR #1259 (opt-in piano filters): the timbre filter keeps state while off and may click when turned on again; the headless self-test and the plugin reset do not cover it. Not verified against current code.

Found by a review of the cloud sessions before archiving them, at main `ed0aecf6f`.

## Higher Goal
No clicks from stale filter state.

## Acceptance Criteria
- [ ] Verified against current main
- [ ] Fixed with tests, or dropped with a reason

## Out of Scope
Anything not named above.

## Summary of Changes
None yet.
