# Terminal visual verification (operator-run)

These checks require a human observing a real terminal window. The coding agent
runs with captured, non-TTY output and cannot see rendered graphics, so it must
not mark a visual item complete on its own.

## What you need

- Repository checked out with Rust 1.100+ available.
- Kitty 0.51+ for the Kitty check; Ghostty 1.4+ for the Ghostty check.
- Run outside tmux. Multiplexed presentation is not supported in this version
  ([ADR-0005](../architecture/decisions/ADR-0005-tmux-deferred.md)).

## Procedure

1. Open a Kitty (or Ghostty) terminal window on the target platform, outside
   tmux.
2. From the repository root, run:

```sh
./scripts/verify-terminal-graphics.sh kitty     # or: ghostty
```

`auto` is also accepted and detects the terminal from environment variables.

3. Focus the window and press Enter. A colored gradient animates five times,
   roughly four seconds total, and is then deleted.
4. Answer the pass/fail questions honestly. Each answer is echoed back
   immediately, followed by a full summary and a confirmation prompt. If a
   recorded answer is wrong, answer `n` to the confirmation and re-answer the
   checks. A `n` answer fails its check; the report is still written.
5. Copy the generated report from `target/visual-check-<terminal>-<timestamp>.json`
   and return it to the agent.

Run this on both macOS and Linux for Kitty, and on macOS and Linux for Ghostty
if both are available. Each run produces a separate timestamped report. The
script still detects tmux, but a report produced inside tmux does not complete a
Phase 0 item; tmux is deferred to a later version.

### Image reuse check

To verify image reuse, placement reuse and update overhead, add the `reuse`
mode:

```sh
./scripts/verify-terminal-graphics.sh kitty reuse     # or: ghostty
```

This transmits the image once, then replaces a single stable placement with
five differently sized updates. The report is
`target/visual-check-reuse-<terminal>-<timestamp>.json`, and driver write
timings are saved to `target/reuse-timing-<terminal>-<timestamp>.log`. Return
both files to the agent. Run it outside tmux.

## What the report contains

- Terminal identity and version, OS, architecture and tmux passthrough state.
- Check mode (`update` or `reuse`) and, for reuse runs, the timing-log path.
- Frame count, image ID and operator answers for gradient visibility, clean
  updates, cleanup and terminal usability; question 2 asks about resizing in
  reuse mode. tmux rendering is recorded when present but is out of scope for
  this version.
- `all_passed`, which is true only when every operator answer was positive.

## Safety properties

- The script refuses to run when stdout is not a TTY, so it cannot corrupt
  captured agent output.
- It validates the terminal identity before emitting escapes.
- The prototype driver refuses non-terminal stdout unless `--force` is given
  and always emits a delete command at the end.
- No answer is inferred by the script; unchecked items remain unchecked in
  `docs/architecture/phase-0-plan.md` until the reports are reviewed.
