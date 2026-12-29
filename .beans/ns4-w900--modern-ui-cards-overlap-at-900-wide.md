---
# ns4-w900
title: Modern UI cards overlap at 900 wide
status: todo
type: bug
created_at: 2026-12-29T18:40:00Z
updated_at: 2026-12-29T18:40:00Z
---

Context: at 900 x 900 the Organ card content runs under the Piano card, the Effects card passes the window edge and `Var 1` covers the `MOD 1` label (`docs/img/gui/uic-now-rotary-900.png`).

Higher Goal: the two column layout fits every window from the 720 minimum up.

Acceptance Criteria:
- [ ] A geometry test compares card and label boxes, not only control boxes, at 720, 900 and 1080 (fails first)
- [ ] No card or label is covered at those widths

Out of Scope: large text sizes, covered by the existing rules.
