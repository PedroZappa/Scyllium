#!/usr/bin/env bash
# Operator-run visual verification for the Phase 3 production presentation path.
#
# The agent cannot observe rendered graphics. This script asks a human to
# confirm what appeared and only writes a report from those answers.

set -euo pipefail

cd "$(dirname "$0")/.."

usage() {
  printf 'Usage: %s [kitty|ghostty|auto] [update|resize]\n' "$0"
}

target="${1:-auto}"
mode="${2:-update}"
case "$target" in
  kitty|ghostty|auto) ;;
  *) usage >&2; exit 2 ;;
esac
case "$mode" in
  update|resize) ;;
  *) usage >&2; exit 2 ;;
esac

if [[ ! -t 1 ]]; then
  echo "Visual verification requires an interactive terminal window." >&2
  echo "Run this script yourself inside Kitty or Ghostty, not through an agent shell." >&2
  exit 2
fi
if [[ -n "${TMUX:-}" ]]; then
  echo "tmux presentation is deferred (ADR-0005); run outside tmux." >&2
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
    echo "Cannot detect Kitty or Ghostty; pass an explicit target." >&2
    exit 2
  fi
fi
case "$target" in
  kitty)
    if [[ "$term_program" != *kitty* && -z "${KITTY_WINDOW_ID:-}" && "$term" != *kitty* ]]; then
      echo "Kitty selected but no Kitty environment marker is present." >&2
      exit 2
    fi
    terminal_version="$(kitty --version 2>/dev/null | head -n 1 || true)"
    ;;
  ghostty)
    if [[ "$term_program" != *ghostty* && -z "${GHOSTTY_RESOURCES_DIR:-}" && "$term" != *ghostty* ]]; then
      echo "Ghostty selected but no Ghostty environment marker is present." >&2
      exit 2
    fi
    terminal_version="$(ghostty --version 2>/dev/null | head -n 1 || true)"
    ;;
esac
terminal_version="${terminal_version:-unknown}"
terminal_version="${terminal_version//\"/\'}"

echo "Building the production presentation probe..."
cargo build --quiet -p scyllium-presentation --bin presentation-probe

frames=5
image_id=77
os_name="$(uname -s)"
arch_name="$(uname -m)"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
if [[ "$mode" == resize ]]; then
  report="target/phase3-visual-resize-${target}-${stamp}.json"
else
  report="target/phase3-visual-${target}-${stamp}.json"
fi

printf '\033[2J\033[H'
printf 'Phase 3 visual check: terminal=%s version=%s os=%s/%s\n' \
  "$target" "$terminal_version" "$os_name" "$arch_name"
printf 'frames=%s image_id=%s\n' "$frames" "$image_id"
if [[ "$mode" == resize ]]; then
  printf 'A CPU-rendered gradient will resize 5 times, then be deleted.\n'
else
  printf 'A CPU-rendered gradient will animate for about %s seconds, then be deleted.\n' \
    "$(( (frames - 1) * 800 / 1000 ))"
fi
read -r -p 'Focus this terminal window, then press Enter to start: ' _
printf '\033[2J\033[H'

probe_args=(--width 160 --height 45 --frames "$frames" --delay 800 --id "$image_id")
if [[ "$mode" == resize ]]; then
  probe_args+=(--resize)
fi
./target/debug/presentation-probe "${probe_args[@]}"

printf '\033[0m\n\n'
echo 'What was rendered? Answer the following checks.'

ask() {
  local prompt="$1" answer
  while true; do
    read -r -p "$prompt [y/n] " answer || answer=""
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
  if [[ "$mode" == resize ]]; then
    update_question='2. Did the same image resize 5 times without stale or leftover frames?'
  fi
  record '1. Did a colored gradient image appear at the cursor position?'
  record "$update_question"
  record '3. Did the image disappear cleanly after the last frame?'
  record '4. Did the terminal remain usable with no stray escape text?'
}

while true; do
  collect_answers
  echo 'Recorded answers:'
  printf '  gradient at cursor: %s\n' "${answers[0]}"
  printf '  clean updates:      %s\n' "${answers[1]}"
  printf '  clean cleanup:      %s\n' "${answers[2]}"
  printf '  terminal usable:    %s\n' "${answers[3]}"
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
  printf '  "phase": 3,\n'
  printf '  "mode": "%s",\n' "$mode"
  printf '  "terminal": "%s",\n' "$target"
  printf '  "terminal_version": "%s",\n' "$terminal_version"
  printf '  "os": "%s",\n' "$os_name"
  printf '  "arch": "%s",\n' "$arch_name"
  printf '  "frames": %s,\n' "$frames"
  printf '  "image_id": %s,\n' "$image_id"
  printf '  "checks": {\n'
  printf '    "gradient_visible": %s,\n' "${answers[0]}"
  printf '    "updates_clean": %s,\n' "${answers[1]}"
  printf '    "cleanup_clean": %s,\n' "${answers[2]}"
  printf '    "terminal_usable": %s\n' "${answers[3]}"
  printf '  },\n'
  printf '  "all_passed": %s\n' "$all_passed"
  printf '}\n'
} > "$report"

echo "Report written to $report"
echo 'Return this file to the agent; the visual item stays open until it is reviewed.'
[[ "$failed" -eq 0 ]] || exit 1
