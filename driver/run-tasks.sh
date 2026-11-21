#!/bin/bash
# run-tasks.sh [start] [end] — run VanCan/Tricycle tasks START..END in order,
# ACCEPT-gated by driver/checks.sh, one commit/task.
# Executor: Hy4 via opencode when Zen serves it (2s pre-flight per task),
# else NVIDIA NIM (gemma-4-31b-it) codegen + deterministic apply.
# No args: resume from the highest task number in git log, run to 150.
# Resumable across VM restarts: state is the git log. Halts on first FAIL.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 1
export PATH="$HOME/.opencode/bin:$HOME/.cargo/bin:$PATH"
mkdir -p driver/logs
LOG="driver/logs/driver.log"
NIM=~/workspace/custom-connectors/custom.legacy-nvidia-nim/bin/nvidia-nim

say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }

# Opencode key (if wired): wreck/.env. Never print it.
if [ -f ~/workspace/wreck/.env ]; then set -a; . ~/workspace/wreck/.env 2>/dev/null; set +a; fi

zen_up() { bash driver/zen-check.sh >/dev/null 2>&1; }

last_done() {
  git log --oneline --grep="vancan-tricycle: task" 2>/dev/null \
    | grep -oE "task [0-9]+" | awk '{print $2}' | sort -n | tail -1
}
START="${1:-}"
END="${2:-150}"
if [ -z "$START" ]; then
  L=$(last_done)
  if [ -n "$L" ]; then START=$((10#$L + 1)); else START=1; fi
fi
START=$((10#$START)); END=$((10#$END))
say "driver start: tasks $START..$END (resume from git log)"

# Fail-closed: refuse to run on a dirty programme tree (uncommitted work
# would get swept into a task commit).
if [ -n "$(git status --porcelain)" ]; then
  say "HALT: programme repo dirty — commit or inspect first:"
  git status --porcelain | head -20 | tee -a "$LOG"
  exit 2
fi

# Tricycle app dir (from task 076 inventory), for dual-repo commits.
tri_dir() {
  if [ -f TRICYCLE_GIS_INVENTORY.md ]; then
    grep -oE "/[^ \"']*tricycle[^ \"']*|/[^ \"']*gis[^ \"']*" TRICYCLE_GIS_INVENTORY.md 2>/dev/null | head -1
  fi
}

task_text() { grep "^$(printf "%03d" "$1") " TASKS-150-2026-11-20.md | head -1; }

task_note() {
  case "$1" in
    107) echo "LITERAL GREP WARNING: the checker runs grep -ri 'can|depot|payout|vancan' over tricycle_router/ and requires ZERO hits. The substring 'can' hides in 'cannot', 'scanner', 'candidate', 'application' — avoid ALL such words in code AND comments. Write 'unable to' not 'cannot', 'search' not 'scan'.";;
    130) echo "LITERAL GREP WARNING: the checker greps gis/ for cans|empties|depots|canners and requires ZERO hits. Avoid those words entirely in the GIS files.";;
    141) echo "The checker greps tricycle_router/ for TODO and requires ZERO hits. Fix or remove every TODO.";;
    142) echo "IMPORTANT: the pt-oracle crate's own tests are UNRUNNABLE (Nov 20 audit: crate unbuildable, 0 run evidence). Verify OUR new gate pure functions' tests pass and paste THAT output into TRICYCLE_TESTS.md. Never claim the crate's tests pass.";;
    073|074|138|139) echo "If the stop rule is already met, log that explicitly with evidence. Do not fabricate a run.";;
    034|110) echo "Verify the 3 commands work by running them in this repo as-is; the full clean-clone test happens at the phase gate.";;
  esac
}

# Extra context files for the NIM path (beyond filenames in the task text).
nim_context_files() {
  case "$1" in
    033) echo "vancan/dispatch/state.rs vancan/dispatch/oracle_gates.rs";;
    041|042|043|044|045|046|047|048|049|050|053) echo "vancan/payout/payout.rs";;
    055) echo "vancan/payout/payout.rs vancan/PAYOUT_TESTS.md";;
    060|062|064|066|068|070|072|073|074|075) echo "vancan/DOGFOOD_LOG.md";;
    100|101|102|103|104|105) find . -path ./.git -prune -o -type d -name tricycle_router -print 2>/dev/null | head -1 | xargs -r find 2>/dev/null | grep -E "\.(rs|ts|js|py)$" | head -5;;
    122|123) echo "GIS_SIMULATION.md";;
    133|134|135|136|137|138|139|140) echo "DOGFOOD_TRICYCLE_LOG.md";;
    142) echo "TRICYCLE_TESTS.md";;
  esac
}

# Resolve a bare filename to an existing repo-relative path (for context).
resolve_file() {
  local b="$1"
  [ -f "$b" ] && { echo "$b"; return; }
  find . -path ./.git -prune -o -path ./driver -prune -o -type f -name "$(basename "$b")" -print 2>/dev/null | head -1 | sed 's|^\./||'
}

hy4_run() {
  # $1 = N padded, $2 = prompt
  timeout 600 opencode run --model opencode/hy4-flash-free --dir "$ROOT" --auto --title "task-$1" "$2" > "driver/logs/task-$1.log" 2>&1
}

nim_run() {
  # $1 = N padded, $2 = n int, $3 = task text, $4 = retry note (may be empty),
  # $5 = tri dir (may be empty), $6 = attempt number
  local N="$1" n="$2" TEXT="$3" RETRY="$4" TRI="$5" A="$6"
  local CTX="" f resolved
  # Target files named in the task text + per-task context files.
  local NAMES
  NAMES=$(echo "$TEXT" | grep -oE "[A-Za-z0-9_./-]+\.(md|json|sql|rs|html|geojson|py|toml)" | sort -u)
  for f in $NAMES $(nim_context_files "$n"); do
    resolved=$(resolve_file "$f")
    if [ -n "$resolved" ] && [ -f "$resolved" ]; then
      CTX="$CTX
--- CURRENT CONTENT: $resolved ---
$(head -c 4000 "$resolved")"
    fi
  done
  local PROMPT="$(cat driver/PROMPT-HEADER-NIM.md)
$TEXT
$(task_note "$n")
$RETRY
$CTX"
  "$NIM" chat --model google/gemma-4-31b-it --max-tokens 4000 --timeout 300 \
    --purpose "vancan-tricycle-150 task $N" --task-class CODEGEN --estimated-value 0.8 \
    --artifact "$ROOT/driver/logs/nim-$N-a$A.txt" \
    "$PROMPT" > "$ROOT/driver/logs/nim-$N-a$A.txt" 2> "$ROOT/driver/logs/nim-$N-a$A.err" || return 1
  python3 driver/nim-apply.py "driver/logs/nim-$N-a$A.txt" "$ROOT" "$TRI" >> "driver/logs/nim-$N-a$A.err" 2>&1 || return 1
  return 0
}

commit_if_dirty() {
  # $1 = repo dir, $2 = message
  if [ -n "$(git -C "$1" status --porcelain)" ]; then
    git -C "$1" add -A && git -C "$1" commit -q -m "$2" || { say "COMMIT FAILED in $1"; return 1; }
    say "committed in $1: $2"
  fi
  return 0
}

for n in $(seq "$START" "$END"); do
  N=$(printf "%03d" "$n")
  TEXT=$(task_text "$n")
  [ -n "$TEXT" ] || { say "HALT: task $N not found in TASKS file"; exit 1; }
  SHORT=$(echo "$TEXT" | cut -c5- | tr -cs 'A-Za-z0-9 -' ' ' | cut -c1-60 | sed 's/  */ /g; s/^ //; s/ $//')
  MSG="vancan-tricycle: task $N - $SHORT"
  say "=== task $N: $SHORT ==="

  # Tricycle tasks: fail closed if the app repo is dirty before we start.
  TRI=""
  if [ "$n" -ge 76 ]; then
    TRI=$(tri_dir)
    if [ -n "$TRI" ] && [ -d "$TRI/.git" ] && [ -n "$(git -C "$TRI" status --porcelain)" ]; then
      say "HALT: tricycle app repo $TRI is dirty before task $N — inspect first."
      git -C "$TRI" status --porcelain | head -20 | tee -a "$LOG"
      exit 2
    fi
  fi

  MODE=nim
  if zen_up; then MODE=hy4; say "Zen UP — Hy4 for task $N"; else say "Zen DOWN — NIM fallback for task $N"; fi
  ATTEMPTS=1; [ "$MODE" = nim ] && ATTEMPTS=2
  RETRY=""
  PASSED=0
  for attempt in $(seq 1 "$ATTEMPTS"); do
    if [ "$MODE" = hy4 ]; then
      PROMPT="$(cat driver/PROMPT-HEADER.md)
$TEXT
$(task_note "$n")"
      if ! hy4_run "$N" "$PROMPT"; then
        say "HALT: opencode run failed/timed out on task $N (see driver/logs/task-$N.log)"
        exit 1
      fi
      grep -q "ACCEPT: PASS" "driver/logs/task-$N.log" || { say "HALT: task $N executor did not report ACCEPT: PASS"; exit 1; }
    else
      if ! nim_run "$N" "$n" "$TEXT" "$RETRY" "$TRI" "$attempt"; then
        if [ "$attempt" -lt "$ATTEMPTS" ]; then
          # Transient write failures (overlay upper full) kill the CLI's
          # output even when the API call succeeded: back off, probe
          # writability, and only then spend another NIM call.
          say "NIM call/apply failed task $N (attempt $attempt) — backing off 60s, probing writability"
          sleep 60
          if ! (echo test > driver/logs/.writetest 2>/dev/null && rm -f driver/logs/.writetest); then
            say "HALT: writes to driver/logs failing (overlay upper full?) — free space, then re-run to resume"
            exit 1
          fi
          RETRY="PREVIOUS ATTEMPT FAILED: your output had no parsable file block. Emit one fenced block per file in EXACTLY this form: \`\`\`<lang> filename=<path> then complete file contents, then \`\`\`. Do not use \`\`\`<lang>=<path>."
          continue
        fi
        say "HALT: NIM call/apply failed on task $N (see driver/logs/nim-$N-a$attempt.err)"
        exit 1
      fi
      if ! grep -q "ACCEPT: PASS" "driver/logs/nim-$N-a$attempt.txt"; then
        if [ "$attempt" -lt "$ATTEMPTS" ]; then
          say "NIM output lacks ACCEPT: PASS task $N (attempt $attempt) — one retry"
          RETRY="PREVIOUS ATTEMPT FAILED: you did not end with exactly ACCEPT: PASS. Do the task and end your output with exactly ACCEPT: PASS on its own line."
          continue
        fi
        say "HALT: task $N NIM output lacks ACCEPT: PASS"
        exit 1
      fi
    fi
    if bash driver/checks.sh "$N" > "driver/logs/check-$N-a$attempt.log" 2>&1; then
      say "checks PASS task $N (mode=$MODE attempt=$attempt)"
      PASSED=1
      break
    fi
    if [ "$attempt" -lt "$ATTEMPTS" ]; then
      say "checks failed task $N (attempt $attempt) — one NIM retry with failure note"
      RETRY="PREVIOUS ATTEMPT FAILED. The deterministic checker said:
$(cat "driver/logs/check-$N-a$attempt.log")
Fix ONLY the failure. Output complete file contents again."
      continue
    fi
    say "HALT: checks failed on task $N:"
    cat "driver/logs/check-$N-a$attempt.log" | tee -a "$LOG"
    say "working tree left dirty for inspection; fix and re-run to resume."
    exit 1
  done
  [ "$PASSED" = "1" ] || exit 1

  # v2.3 REGRESSION GUARD: NIM full-file edits overwrite earlier tasks'
  # content in the same file (proven at the A1 gate Nov 20: schema.sql lost
  # 5 tables, dispatch.rs lost assign_driver/haversine, driver/admin HTML
  # lost whole views — while every per-task check passed at the time).
  # After each task passes, re-run EVERY completed task's check (content
  # only; REGRESS=1 skips cargo test). Halt on any regression.
  for r in $(seq 1 "$n"); do
    R=$(printf "%03d" "$r")
    if ! REGRESS=1 bash driver/checks.sh "$R" > driver/logs/regress-tmp.log 2>&1; then
      say "HALT: REGRESSION — task $R check now fails after task $N:"
      cat driver/logs/regress-tmp.log | tee -a "$LOG"
      exit 1
    fi
  done

  commit_if_dirty "$ROOT" "$MSG" || exit 1
  if [ -n "$TRI" ] && [ -d "$TRI" ]; then
    if [ ! -d "$TRI/.git" ]; then
      say "tricycle app dir $TRI is not a git repo — initializing (local identity only)"
      git -C "$TRI" init -q -b main
      git -C "$TRI" config user.name "Lucidota"
      git -C "$TRI" config user.email "lucidota@lucidota.local"
      git -C "$TRI" config commit.gpgsign false
    fi
    commit_if_dirty "$TRI" "$MSG" || exit 1
  fi

  sleep 15
done
say "driver done: tasks $START..$END complete"
