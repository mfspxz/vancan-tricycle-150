# VanCan + Tricycle GIS — 150 Tiny Tasks

Work order: `TASKS-150-2026-11-20.md` (sha256 `f63b181903c87990…`, wsign OK).
Dispatch: `DISPATCH-TO-PT-ORACLE-CHAT.md`.

- **App A — VanCan** (tasks 001–075): empties/canners, **simulation only today**, canner 69%.
  Lives in `vancan/`.
- **App B — Tricycle GIS** (tasks 076–150): routing, **NO cans ever**.
  Lives in the existing tricycle GIS app (found by task 076), NOT in `vancan/`.

Rules: separate apps, never merged. One task = one commit, ACCEPT-gated.
No LLM decides money or routing — pure functions + deterministic gates only.

Driver: `driver/run-tasks.sh [start] [end]` — runs tasks in order through
Hy4 (opencode), verifies ACCEPT deterministically, commits on pass.
State is the git log: resume = highest task number in `git log`.
See `driver/README.md`.

Audit constraint (2026-11-20 pt-oracle deep audit): the pt-oracle crate is
NOT a working truth gate (gate.rs orphaned, default gate proves any
non-empty claim, unbuildable, 0 run evidence). The task list's "oracle
ALLOW/DENY" gates are built as NEW deterministic pure functions in each
app. Never import or call the pt-oracle crate. Never cite it as working.

## How to run tricycle routing (3 commands)

The router is a single standalone file, `tricycle_router/src/routing.rs`
— not wired into any cargo build, no npm, no server. Run from the repo
root. Tested on a clean clone 2026-11-21 (41 passed, 0 failed).

1. Compile the router tests (rustc lives under `~/.cargo/bin`, which is
   not on the default PATH, so the export is part of the command):

   `export PATH="$HOME/.cargo/bin:$PATH" && rustc --test tricycle_router/src/routing.rs -o /tmp/routing-test`

2. Run them:

   `/tmp/routing-test`

3. Verify the separation rule — no cans, depots, payouts, or VanCan
   words anywhere in the router (expect no output):

   `grep -rin "can\|depot\|payout\|vancan" tricycle_router/`

CORRECTION NOTE: the first version of this section (committed as task
110) replaced this whole README with a fake "Tricycle GIS" page claiming
"inventory management" and three npm commands (`npm install`,
`npm run init-gis`, `npm start`) — none of which exist; there is no
package.json, no Node, no npm in this repo or in the GIS app. The
original README was restored byte-identical and this section was added
by the orchestrator. History is not rewritten: the fabricated commit
stands; the correction lives here.
