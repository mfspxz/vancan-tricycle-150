# VanCan

## Summary

Seven simulation runs done (SIM-001 through SIM-007), 1 real break
found and fixed (the missing Cancel transition — task 066, the only
backward state transition, DriverAssigned back to LotPosted), 0
payout errors. Split 69/21/10 (canner/driver/VanCan) with per-lot
flooring — the remainder always lands in VanCan, the sum always
exact, no floats. State machine and gates verified: 30 cargo tests
pass, sweep 001–150 clean. No live pickup was done, by design —
everything is simulation only (`is_simulated=true`), no real money
moved. Open limitation, recorded not fixed: the A1 UIs are static
HTML with no live state binding, so lot state changes never display.
This summary is VanCan only — the tricycle summary lives at the top
of DOGFOOD_TRICYCLE_LOG.md, and the apps stay separate.

## Core Mission
VanCan is a simulation-only system for the collection of empties.

**NOTE: NO LIVE PICKUP TESTING TODAY. All dogfood today = simulation / tabletop.**

## Business Rules
- **Scope**: Empties only.
- **Payout Split**:
    - Canner: 69%
    - Driver: 21%
    - VanCan: 10%
- **Money Math**:
    - Integer cents only.
    - No floats.
    - Every payout must sum exactly to the total redeemed deposit.
- **Payout Performance**:
    - Canner payout = 69% on 100% of payouts, 0 errors.
    - Total redeemed sum = 100% of payouts, 0 errors.
- **Simulation Mode**:
    - `is_simulated=true`
    - All actions labeled SIMULATED.
    - `REAL_PAYOUTS=false` (Ledger/fake money only).

## Technical Constraints
- **Architecture**: Rust-first for all pure functions (dispatch, payout, state machine, router, gates).
- **UI**: Static HTML + vanilla JS. No frameworks.
- **Money Logic**: Centralized in Rust `split_payout`. UI displays precomputed numbers.
- **Deterministic**: No LLM-based routing or money decisions. Pure functions and deterministic gates only.

## Operational Targets
- **No lost lots**: 0
- **No double-assignments**: 0
- **Driver Acceptance**: <30s after lot posted (v1 target, simulated).
- **Depot Receipt**: Entered within 1 hour of dropoff (simulated time).
- **Rejected Count**: Logged on 100% of lots.
