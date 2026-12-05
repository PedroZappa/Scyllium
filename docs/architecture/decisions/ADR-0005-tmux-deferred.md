# ADR-0005 — Defer tmux presentation support

- **Status:** Accepted (deferred to a later version)
- **Date:** 2026-12-05

## Context

ADR-0003 selected direct APC transmission first and explicitly named tmux
passthrough and Unicode placeholders as compatibility follow-ups. `SPEC.md`
§2.3 and §13.4 require tmux to be treated as a separate compatibility concern;
the Phase 0 exit criterion for terminal graphics concerns continuous updates in
Kitty and Ghostty directly.

## Problem

Operator checks of direct presentation passed in Kitty and Ghostty on macOS and
Linux, but tmux checks failed. The project had to decide whether to keep
changing the prototype inside Phase 0 or defer multiplexer support.

## Evidence

- Direct presentation before any frame-sequence change: four operator reports
  with all checks `true` — `target/visual-check-kitty-20261204T170836Z.json`,
  `target/visual-check-ghostty-20261204T170750Z.json`,
  `target/visual-check-kitty-20261205T102454Z.json` and
  `target/visual-check-ghostty-20261205T102350Z.json`.
- The first tmux reports were discarded as contradictory. Later Kitty tmux
  reports (`target/visual-check-kitty-20261205T104004Z.json` and
  `target/visual-check-kitty-20261205T104102Z.json`) showed the image rendering
  but failed `updates_clean` and sometimes `cleanup_clean`; no valid Ghostty
  tmux report was returned.
- A protocol-based change — delete before retransmission, transmit data only
  with `a=t`, and reuse placement ID `p=1` — did not fix tmux and regressed the
  direct path: `target/visual-check-ghostty-20261205T104635Z.json` and
  `target/visual-check-kitty-20261205T104838Z.json` both report
  `updates_clean: false`, with Ghostty also reporting `terminal_usable: false`.
  Later tmux reports also failed. The change was reverted.

## Considered alternatives

1. Continue tuning the direct APC frame sequence until tmux updates are clean.
2. Adopt Unicode placeholders (`U=1`, `U+10EEEE`) for multiplexed sessions.
3. Defer tmux and Unicode-placeholder presentation to a later version, keeping
   the operator-verified direct path unchanged.

## Decision

Alternative 3. Multiplexed presentation is not a supported target in the first
version. The prototype is restored to the frame sequence verified by the four
passing direct reports. tmux passthrough, Unicode placeholders and the
non-supporting-terminal fallback are deferred.

## Rationale

The direct path already satisfies the Phase 0 exit criterion. The only tested
attempt to fix tmux made a verified path fail, so further speculative changes
are not justified inside this phase. Deferral follows ADR-0003 and keeps the
presentation backend's design boundary intact; it does not add a second
transmission strategy before its requirements are demonstrated.

## Consequences

- The Phase 0 tmux item is recorded as deferred, not passed.
- Users must be told that graphics are unsupported inside tmux in the first
  version; the visual-check documentation will mark tmux runs as out of scope.
- A later version needs a dedicated decision between direct passthrough and
  Unicode placeholders, with fresh operator evidence.
- The production Presentation Backend must still detect capabilities with a
  PTY query and fail gracefully on unsupported environments.

## Known limitations

- No valid Ghostty tmux report exists; early Kitty tmux reports were
  contradictory and were discarded.
- The non-supporting-terminal fallback has not been tested.
- The reason for the direct-path regression is unconfirmed. The reverted
  sequence is known to work, not proven to be optimal.
