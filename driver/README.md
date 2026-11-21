# Driver — how the 150 tasks run

## Run

```bash
bash driver/run-tasks.sh            # resume from git log, run to 150
bash driver/run-tasks.sh 1 10       # tasks 001-010 only (validation batch)
bash driver/run-tasks.sh 36 55      # one phase
```

## Loop (per task)

1. Prompt = `driver/PROMPT-HEADER.md` + task text + per-task note.
2. `opencode run --model opencode/hy4-flash-free --dir <repo> --auto`
   (600s timeout). Output to `driver/logs/task-NNN.log`.
3. Executor must end with `ACCEPT: PASS`.
4. `driver/checks.sh NNN` must pass (deterministic: file/grep/cargo test).
5. v2.3 REGRESSION GUARD: re-run every completed task's check (content
   only; `REGRESS=1` skips cargo test). NIM full-file edits overwrite
   earlier tasks' content in the same file — proven at the A1 gate Nov 20
   (schema.sql lost 5 tables, dispatch.rs lost assign_driver/haversine,
   driver/admin HTML lost whole views, while every per-task check passed
   at the time). Halt on any regression.
6. Commit in programme repo (and tricycle app repo, if touched) with
   `vancan-tricycle: task NNN - <short>`. Sleep 15s. Next task.

## Halts (fail-closed, fix and re-run to resume)

- No opencode credentials / no OPENCODE_API_KEY → exit 2 (main chat wires).
- Executor fails, times out, or no `ACCEPT: PASS` → exit 1.
- Checks fail → exit 1, tree left dirty for inspection.
- Programme repo dirty at start, or tricycle app repo dirty before a
  tricycle task → exit 2 (never sweep someone else's uncommitted work into a
  task commit).
- NIM call/apply failure → 60s backoff + writability probe before the one
  retry; if writes are failing (overlay upper full), halt with that
  diagnosis instead of burning another NIM call.

## Logs

- Per-attempt files: `driver/logs/nim-NNN-a<attempt>.txt/.err`,
  `driver/logs/check-NNN-a<attempt>.log` (attempt 1 forensics survive a
  retry). Hy4: `driver/logs/task-NNN.log`. Driver: `driver/logs/driver.log`.

## State

- Progress = git log (highest `vancan-tricycle: task NNN`). No state file.
- Logs: `driver/logs/` (gitignored).

## Phase gates (orchestrator, not the driver)

At each phase boundary the orchestrator spot-runs the test suites,
re-reads the phase outputs, flips the Notion phase row, and reports to
Zack in the pt-oracle side chat. DONE = all 150 + 3 clean VanCan sim
runs + 3 clean tricycle dry runs + 0 payout errors + 0 cross-contamination.

## Audit constraint

pt-oracle crate is NOT a working truth gate (Nov 20 deep audit). All
"oracle gates" are new deterministic pure functions in the apps.
Never import/call/cite the crate as working.
