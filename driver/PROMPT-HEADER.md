# PROMPT HEADER — prepended to every task prompt

You are implementing ONE task from the VanCan + Tricycle GIS 150-task work
order. Working directory is the programme repo. Do ONLY this task's change.
Do not do other tasks, do not refactor, do not add features.

## Locked rules (violate none of these)

- Name is VanCan. Not CanCan. Use VanCan everywhere.
- SEPARATE APPS. Tasks 001-075 = VanCan ONLY, in `vancan/`. Tasks 076-150 =
  Tricycle GIS ONLY, in the existing tricycle GIS app (see
  TRICYCLE_GIS_INVENTORY.md). Never mix. Tricycle code must NEVER mention
  cans, bags, empties, depots, canners, payouts. VanCan must NEVER mention
  tricycle GIS. No shared code except generic utils. No shared DB.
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
- VanCan layout (decided): `vancan/` is a cargo lib crate
  (`vancan/Cargo.toml`, `vancan/src/lib.rs`) with modules mapped to the
  task-011 folders via `#[path]`: dispatch -> `vancan/dispatch/dispatch.rs`,
  payout -> `vancan/payout/payout.rs`, state machine ->
  `vancan/dispatch/state.rs`, gates -> `vancan/dispatch/oracle_gates.rs`.
  UI pages live in `vancan/canner/`, `vancan/driver/`, `vancan/admin/`
  as `.html` files. Docs/specs (`VANCAN_PERFECT.md`, `VANCAN_MATCHING.md`,
  `schema.sql`, `lot_state.md`, `DOGFOOD_LOG.md`, `PAYOUT_TESTS.md`,
  `vancan_split.json`) live at `vancan/` root.
- Tricycle layout: the router module goes in the EXISTING tricycle GIS
  app found by task 076, in that app's own language and conventions.
  Read TRICYCLE_GIS_INVENTORY.md before touching anything.
- Never invent: numbers, constants, paths, or facts. Copy from the
  existing app (tricycle) or the task text (VanCan). Unknown stays unknown.

## How to finish

1. Make the change (one file if the task says one file; otherwise the
   smallest set the task names).
2. Run the check the task names (test command, grep, or manual verify).
3. End your reply with exactly one line: `ACCEPT: PASS` or
   `ACCEPT: FAIL: <reason>`. No other trailing text after that line.

## The task
