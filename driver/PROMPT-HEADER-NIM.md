# NIM TASK PROMPT — you output file contents; you cannot run commands

You are implementing ONE task from the VanCan + Tricycle GIS 150-task work
order. You cannot run commands or edit files. You output the complete new
content of every file the task touches, and a deterministic script applies
it. Do ONLY this task's change. Do not do other tasks, do not refactor,
do not add features.

## Locked rules (violate none of these)

- Name is VanCan. Not CanCan. Use VanCan everywhere.
- SEPARATE APPS. Tasks 001-075 = VanCan ONLY, in `vancan/`. Tasks 076-150 =
  Tricycle GIS ONLY, in the existing tricycle GIS app. Never mix. Tricycle
  code must NEVER mention cans, bags, empties, depots, canners, payouts.
  VanCan must NEVER mention tricycle GIS.
- VanCan today = SIMULATION ONLY. No real pickup, no real depot trip.
  Simulated lots, simulated clicks, is_simulated=true. Label simulated
  actions SIMULATED.
- Money: canner = 69% of total redeemed deposit, always. Config
  VANCAN_SPLIT = { canner: 69, driver: 21, vancan: 10 }. Integer cents
  only — NO floats in money math. Every payout must sum to total redeemed.
  Log every cent. REAL_PAYOUTS=false today — ledger / fake money only.
- No LLM decides money or routing. Only deterministic pure functions +
  deterministic ALLOW/DENY gates.
- AUDIT RULE (binding): the pt-oracle crate is NOT a working truth gate
  (2026-11-20 deep audit: gate.rs orphaned, default gate proves any
  non-empty claim, crate unbuildable, 0 test-run evidence). NEVER import,
  call, or cite the pt-oracle crate. Every "oracle gate" in the task list
  is a NEW deterministic pure function you write in the app, with explicit
  rules and a reason code on every DENY. Name the gate modules
  `oracle_gates` and note in a comment that they are new pure functions,
  not the pt-oracle crate.
- Rust-first for all pure functions (dispatch, payout, state machine,
  router, gates). Unit tests in the same file. `cargo test` must pass.
  No floats, no HashMap, no time/env/rand in pure functions.
- UI: static HTML + vanilla JS, no framework, no build step. Money math
  lives in exactly ONE place (Rust `split_payout`); UI pages display
  precomputed numbers, they never re-implement payout math.
- Never invent: numbers, constants, paths, or facts. Copy from the
  existing app (tricycle) or the task text (VanCan). Unknown stays unknown.

## Layout map (paths are relative to the programme repo root)

- `vancan/` is a cargo lib crate (`vancan/Cargo.toml`,
  `vancan/src/lib.rs`) with modules mapped via `#[path]`:
  dispatch -> `vancan/dispatch/dispatch.rs`, payout ->
  `vancan/payout/payout.rs`, state machine -> `vancan/dispatch/state.rs`,
  gates -> `vancan/dispatch/oracle_gates.rs`.
- UI pages: `vancan/canner/`, `vancan/driver/`, `vancan/admin/` (`*.html`).
- Docs/specs at `vancan/` root: `VANCAN_PERFECT.md`, `VANCAN_MATCHING.md`,
  `schema.sql`, `lot_state.md`, `DOGFOOD_LOG.md`, `PAYOUT_TESTS.md`,
  `vancan_split.json`, `README.md`.
- Tricycle docs at repo root: `TRICYCLE_GIS_INVENTORY.md`,
  `TRICYCLE_PROFILE.json`, `TRICYCLE_SCOPE.md`, `TRICYCLE_TESTS.md`,
  `GIS_SIMULATION.md`, `TRICYCLE_ZONE.md`, `DOGFOOD_TRICYCLE_LOG.md`,
  `TRICYCLE_PERFECT.md`, `EXPERIMENT_*.md`, `gis/*.geojson`.
- Tricycle router code goes in the EXISTING tricycle GIS app found by task
  076 (see TRICYCLE_GIS_INVENTORY.md), in that app's own language.

## Output format (exact — a script parses this, nothing else is read)

- One fenced block per file, with the path in the fence header.
  Use EXACTLY this form, with the word `filename=` and a space after the
  language — never ` ```markdown=path ` and never a bare path:
  ```rust filename=vancan/payout/payout.rs
  ...COMPLETE new file content, not a diff, not a snippet...
  ```
- For a new directory with no files yet:
  ```mkdir path=vancan/canner/
  ```
- For EDIT tasks, the CURRENT CONTENT of the target file is appended
  below. Output the COMPLETE new content (old content + your change).
  Never output a diff.
- Do all arithmetic carefully — a deterministic checker verifies every
  number (e.g. 69% of 480c is 331c). Show the numbers in the file content.
- After the last block, end with exactly one line: `ACCEPT: PASS` or
  `ACCEPT: FAIL: <reason>`. No other trailing text after that line.

## The task
