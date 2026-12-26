---
# ns4-sg94
title: Plugin editor scale and size on Windows HiDPI (issue 994)
status: in-progress
type: bug
created_at: 2026-12-22T00:00:00Z
updated_at: 2026-12-26T00:00:00Z
---

## Context

Issue #994: on a 300 % 4K display the plugin editor is tiny in Sandyne and clipped in Ableton Live with auto-scale off.

## Higher Goal

The plugin editor looks like the standalone app in any host.

## Acceptance Criteria

- [x] Without a host content scale, render and size at the monitor DPI
- [x] Shrink the window to fit the monitor work area
- [x] Unit tests for the rules
- [x] Say why the editor is blurry when Windows enlarges it (auto-scale on) and how to fix it
- [x] The size stays when Live's auto-scale is switched (three causes, D502)
- [x] With auto-scale off the whole editor shows on NVIDIA cards (D502)
- [x] A size restored into an open editor is applied and kept; a failed offscreen frame is skipped and retried (unit tests only)
- [ ] Checked on Windows in Ableton Live (auto-scale on and off) and Sandyne

## Out of Scope

Linux scale detection, host-driven resizing.

## Summary of Changes

`vendor/nih_plug_egui` (`dpi.rs`, `editor.rs`, `lib.rs`), D502, `docs/specs/daw-plugin.md`. Follow-ups: `editor/stretch_notice.rs` in `nord-plugin`, `copy_present.rs` in `vendor/egui-baseview`, `target_slot.rs` and the restored-size resize (review of PR 1577, not checked in Live).
