#!/usr/bin/env bash
# Operator-run visual verification for the Kitty graphics prototype.
#
# This script must be run interactively inside Kitty or Ghostty. It emits a
# short animation and asks the operator to confirm what was actually rendered,
# then writes a machine-readable report to target/. It never marks a check as
# passed without an operator answer.

set -euo pipefail

cd "$(dirname "$0")/.."

usage() {
  printf 'Usage: %s [kitty|ghostty|auto] [update|reuse]\n' "$0"
}

target="${1:-auto}"
mode="${2:-update}"
case "$target" in
  kitty|ghostty|auto) ;;
  *) usage >&2; exit 2 ;;
esac
case "$mode" in
  update|reuse) ;;
  *) usage >&2; exit 2 ;;
esac

if [[ ! -t 1 ]]; then
  echo "Visual verification requires an interactive terminal window." >&2
  echo "Run this script yourself inside Kitty or Ghostty, not through an agent shell." >&2
  exit 2
fi

term_program="${TERM_PROGRAM:-}"
term="${TERM:-}"

if [[ "$target" == auto ]]; then
  if [[ "$term_program" == *kitty* || -n "${KITTY_WINDOW_ID:-}" || "$term" == *kitty* ]]; then
    target=kitty
  elif [[ "$term_program" == *ghostty* || -n "${GHOSTTY_RESOURCES_DIR:-}" || "$term" == *ghostty* ]]; then
    target=ghostty
  else
    echo "Cannot detect Kitty or Ghostty from TERM/TERM_PROGRAM." >&2
    echo "Run with an explicit target: $0 kitty  or  $0 ghostty" >&2
    exit 2
  fi
fi

case "$target" in
  kitty)
    if [[ "$term_program" != *kitty* && -z "${KITTY_WINDOW_ID:-}" && "$term" != *kitty* ]]; then
      echo "Kitty was selected but no Kitty environment marker is present." >&2
      exit 2
    fi
    terminal_version="$(kitty --version 2>/dev/null | head -n 1 || true)"
    ;;
  ghostty)
    if [[ "$term_program" != *ghostty* && -z "${GHOSTTY_RESOURCES_DIR:-}" && "$term" != *ghostty* ]]; then
      echo "Ghostty was selected but no Ghostty environment marker is present." >&2
      exit 2
    fi
    terminal_version="$(ghostty --version 2>/dev/null | head -n 1 || true)"
    ;;
esac
terminal_version="${terminal_version:-unknown}"
terminal_version="${terminal_version//\"/\'}"

tmux_passthrough="not-applicable"
if [[ -n "${TMUX:-}" ]]; then
  if command -v tmux >/dev/null 2>&1; then
    tmux_passthrough="$(tmux show -gv allow-passthrough 2>/dev/null || echo unknown)"
    if [[ "$tmux_passthrough" != on ]]; then
      echo "tmux detected but passthrough is not enabled." >&2
      echo "Enable it first: tmux set -g allow-passthrough on" >&2
      exit 2
    fi
  else
    tmux_passthrough="unknown"
    echo "Warning: TMUX is set but tmux is not on PATH; passthrough cannot be verified." >&2
  fi
fi

echo "Building the graphics prototype..."
cargo build --quiet -p kitty-graphics-probe --bin kitty-graphics-probe

frames=5
image_id=77
os_name="$(uname -s)"
arch_name="$(uname -m)"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
if [[ "$mode" == reuse ]]; then
  report="target/visual-check-reuse-${target}-${stamp}.json"
  timing_log="target/reuse-timing-${target}-${stamp}.log"
else
  report="target/visual-check-${target}-${stamp}.json"
  timing_log=""
fi

printf '\033[2J\033[H'
printf 'Scyllium visual check: terminal=%s version=%s os=%s/%s\n' \
  "$target" "$terminal_version" "$os_name" "$arch_name"
printf 'tmux=%s passthrough=%s frames=%s image_id=%s\n' \
  "${TMUX:+yes}" "$tmux_passthrough" "$frames" "$image_id"
if [[ "$mode" == reuse ]]; then
  printf 'One transmitted gradient will be resized %s times, then be deleted.\n' \
    "$frames"
else
  printf 'A colored gradient will animate for about %s seconds, then be deleted.\n' \
    "$(( (frames - 1) * 800 / 1000 ))"
fi
read -r -p 'Focus this terminal window, then press Enter to start: ' _
printf '\033[2J\033[H'

driver_args=(--emit --width 160 --height 45 --frames "$frames" --delay 800 --id "$image_id")
if [[ "$mode" == reuse ]]; then
  driver_args+=(--reuse)
  ./target/debug/kitty-graphics-probe "${driver_args[@]}" 2> "$timing_log"
  cat "$timing_log" >&2
else
  ./target/debug/kitty-graphics-probe "${driver_args[@]}"
fi

printf '\033[0m\n\n'
echo 'What was rendered? Answer the following checks.'

ask() {
  local prompt="$1" answer
  while true; do
    read -r -p "$prompt [y/n] " answer || answer=""
    # Terminals may deliver a trailing carriage return or stray spaces with
    # Enter; normalize those before matching so a plain "n" is accepted.
    answer="${answer//$'\r'/}"
    answer="${answer//[[:space:]]/}"
    case "$answer" in
      y|Y|yes|YES|Yes) return 0 ;;
      n|N|no|NO|No) return 1 ;;
      *) printf "Unrecognized answer: '%s'. Please answer y or n.\n" "$answer" ;;
    esac
  done
}

answers=()
failed=0
record() {
  local prompt="$1"
  if ask "$prompt"; then
    answers+=(true)
    echo "Recorded: $prompt -> yes"
  else
    answers+=(false)
    echo "Recorded: $prompt -> no"
    failed=1
  fi
}

collect_answers() {
  answers=()
  failed=0
  local update_question='2. Did the image update 5 times without stale or leftover frames?'
  if [[ "$mode" == reuse ]]; then
    update_question='2. Did the same image resize 5 times without stale or leftover frames?'
  fi
  record '1. Did a colored gradient image appear at the cursor position?'
  record "$update_question"
  record '3. Did the image disappear cleanly after the last frame?'
  record '4. Did the terminal remain usable with no stray escape text?'
  if [[ -n "${TMUX:-}" ]]; then
    record '5. Did the image render correctly through tmux?'
  fi
}

while true; do
  collect_answers
  echo 'Recorded answers:'
  printf '  1 gradient at cursor: %s\n' "${answers[0]}"
  printf '  2 clean updates:      %s\n' "${answers[1]}"
  printf '  3 clean cleanup:      %s\n' "${answers[2]}"
  printf '  4 terminal usable:    %s\n' "${answers[3]}"
  if ask 'Are these answers correct?'; then
    break
  fi
  echo 'Re-answering all checks.'
done

all_passed=true
if [[ "$failed" -ne 0 ]]; then
  all_passed=false
fi

{
  printf '{\n'
  printf '  "schema_version": 1,\n'
  printf '  "mode": "%s",\n' "$mode"
  if [[ -n "$timing_log" ]]; then
    printf '  "timing_log": "%s",\n' "$timing_log"
  else
    printf '  "timing_log": null,\n'
  fi
  printf '  "terminal": "%s",\n' "$target"
  printf '  "terminal_version": "%s",\n' "$terminal_version"
  printf '  "os": "%s",\n' "$os_name"
  printf '  "arch": "%s",\n' "$arch_name"
  printf '  "inside_tmux": %s,\n' "$([[ -n "${TMUX:-}" ]] && echo true || echo false)"
  printf '  "tmux_passthrough": "%s",\n' "$tmux_passthrough"
  printf '  "frames": %s,\n' "$frames"
  printf '  "image_id": %s,\n' "$image_id"
  printf '  "checks": {\n'
  printf '    "gradient_visible": %s,\n' "${answers[0]}"
  printf '    "updates_clean": %s,\n' "${answers[1]}"
  printf '    "cleanup_clean": %s,\n' "${answers[2]}"
  printf '    "terminal_usable": %s' "${answers[3]}"
  if [[ -n "${TMUX:-}" ]]; then
    printf ',\n    "tmux_rendered": %s\n' "${answers[4]}"
  else
    printf '\n'
  fi
  printf '  },\n'
  printf '  "all_passed": %s\n' "$all_passed"
  printf '}\n'
} > "$report"

echo "Report written to $report"
echo 'Return this file to the agent; the plan item stays open until it is reviewed.'
[[ "$failed" -eq 0 ]] || exit 1
