# VanCan Dogfood Log

This log tracks the simulation of lot processing, payout calculations, and gate results.
All entries today are SIMULATED.

## Summary (task 075, 2026-11-21)

- Sim runs done: 7 (SIM-001 through SIM-007), all SIMULATED.
- Breaks fixed: 1 real break — run 4's missing cancel path, fixed
  at 066 (Cancel event, DriverAssigned -> LotPosted). Two other
  claimed breaks at 059 were adjudicated not-breaks at 061
  (rounding is by design per 043; depot validation already gated
  at 049). One limitation stays open: the A1 UIs are static HTML
  with no live state binding (feature gap, not a run break).
- Payout errors: 0. Every split in every run sums exactly.
- Last 3 runs (5, 6, 7) clean — no Sim Run 8 needed (073/074).

NOTE: NO LIVE PICKUP DONE TODAY BY DESIGN. Live testing is a
future separate task, not today.

## Log Template
| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| YYYY-MM-DD | ID-000 | true | 0c | 0c | 0c | 0c | 0c | 0c | 0c | None |

## Entries

### SIM RUN 1 — Lot SIM-001 (2026-11-20)

**Task 057: lot created (SIMULATED).** 40 cans, 10 plastic, 0 glass = 50 items.
Estimated 500c (50 x 10c). Posted in the canner UI. No pickup initiated.

**Task 058: driver accept, pickup, depot receipt (all SIMULATED).**
State machine: LOT_POSTED -> DRIVER_ASSIGNED -> PICKED_UP ->
DEPOT_RECEIPT_ENTERED. Depot receipt entered: depot 48 items, rejected
2 items, total 480c. Payout via split_payout(480, 69):
- Total: 480c
- Canner (69%): floor(480 * 69 / 100) = 331c
- Driver (21%): floor(480 * 21 / 100) = 100c
- VanCan (remainder): 480 - 331 - 100 = 49c
- Sum: 331 + 100 + 49 = 480c. Canner payout verified at 331c.

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-001 | true | 500c | 480c | 2 items | 480c | 331c | 100c | 49c | None |

**Task 060: SIM RUN 1 FIX (CORRECTED at 061).** The original 060 note
said "zero breaks" — that contradicted the 059 entry in this same
file, which I had not read. The 059 entry lists 3 claimed breaks;
on review: (1) UI/state mismatch — REAL as a limitation (the A1
UIs are static HTML with no live state binding, so PICKED_UP never
shows); fixing it would be a new feature (live JS binding), which
060 forbids, so it is recorded, not fixed. (2) Payout rounding —
NOT a break: the remainder-to-VanCan rule is by design (task 043),
proven by test. (3) Depot input validation — NOT a break: the
049 gate (depot_count) already DENYs rejected > estimated. So the
fix pass changed no code: 2 of 3 claims were not breaks, and the
1 real limitation is out of scope for a fix pass. Recorded here
so the next fix pass starts from the truth.

**Task 059: SIM RUN 1 LOG (SIMULATED=true).**
Simulation complete. Top 3 breaks identified:
1. UI/State mismatch: Canner UI did not reflect "PICKED_UP" state in real-time.
2. Payout rounding: VanCan share (10%) calculation relies on remainder subtraction to ensure sum matches total exactly.
3. Depot input: No validation for "rejected items" count vs "total items" count in simulation input.

### SIM RUN 2 — Lot SIM-002 (2026-11-20)

**Task 061: different mix (SIMULATED).** 80 cans, 20 glass = 100 items.
Estimated 1000c (100 x 10c; glass counts 10c like cans — see the
046 mix test). Same sim loop as run 1: LOT_POSTED -> DRIVER_ASSIGNED
-> PICKED_UP -> DEPOT_RECEIPT_ENTERED. Depot receipt entered: depot
100 items, rejected 0 items, total 1000c. Payout via split_payout(1000, 69):
- Total: 1000c
- Canner (69%): floor(1000 * 69 / 100) = 690c
- Driver (21%): floor(1000 * 21 / 100) = 210c
- VanCan (remainder): 1000 - 690 - 210 = 100c
- Sum: 690 + 210 + 100 = 1000c.

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-002 | true | 1000c | 1000c | 0 items | 1000c | 690c | 210c | 100c | None |

**Task 062: SIM RUN 2 FIX.** Run 2 recorded zero breaks (Breaks: None
above), so there was nothing to fix. No code changed, no new features
added. The one carried-over limitation from run 1 (static UIs show
no live state binding) is still open and still out of scope for a
fix pass — fixing it would be a new feature, not a fix.

### SIM RUN 3 — Lot SIM-003 (2026-11-20)

**Task 063: high-reject sim (SIMULATED).** Estimated 100 items
(1000c). Depot receipt entered: depot 70 items, rejected 30 items,
total 700c. Rejected 30% of estimate — over the 20% line, so
payout_status(100, 30) returns Review (task 050 rule). The payout
is COMPUTED but HELD: status REVIEW means do NOT auto-pay.
Split via split_payout(700, 69):
- Total: 700c
- Canner (69%): floor(700 * 69 / 100) = 483c
- Driver (21%): floor(700 * 21 / 100) = 147c
- VanCan (remainder): 700 - 483 - 147 = 70c
- Sum: 483 + 147 + 70 = 700c.
- Status: REVIEW — held for human review, not auto-paid.
REVIEW trigger verified: 30% > 20%.

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-003 | true | 1000c | 700c | 30 items | 700c | 483c | 147c | 70c | REVIEW hold |

**Task 064: SIM RUN 3 FIX.** Run 3's REVIEW hold was the system
working correctly (30% rejects -> Review -> held, not auto-paid),
not a break — so there was nothing to fix. No code changed, no
new features added. The one carried-over limitation (static UIs
show no live state binding) is still open and still out of scope
for a fix pass.

### SIM RUN 4 — Lot SIM-004 (2026-11-20)

**Task 065: driver cancels mid-pickup (SIMULATED).** Lot SIM-004:
60 cans, 0 plastic, 0 glass = 60 items, estimated 600c. Driver A
assigned (LOT_POSTED -> DRIVER_ASSIGNED via Assign). Driver A then
cancels mid-pickup (simulated). REASSIGN FAILED — the state machine
has NO cancel path: StateEvent has no Cancel variant, and the
machine's rule is "no returning to previous states", so there is
no legal transition back to LOT_POSTED. Re-assigning the lot is
also DENY'd (transition(DriverAssigned, Assign) is illegal — the
lot is already assigned). The lot is stuck in DRIVER_ASSIGNED, and
the 030 gate means driver A keeps holding it and cannot take
another lot either. Reassign time: N/A — reassign never completed.
No payout computed (lot never reached the depot). This is a REAL
break, flagged for the 066 fix pass: the state machine needs a
Cancel event (DriverAssigned -> LotPosted) for reassign to exist.

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-004 | true | 600c | — | — | — | — | — | — | No cancel path — reassign FAILED |

**Task 066: SIM RUN 4 FIX.** Run 4's break is FIXED. The state
machine gained a Cancel event: transition(DriverAssigned, Cancel)
-> LotPosted, the ONLY backward transition. A cancelled lot can
now be reassigned (SIM-004's path works: Assign -> Cancel ->
Assign). Cancel is legal ONLY from DriverAssigned — not from
LotPosted (nothing to cancel) and not from PickedUp (the driver
has the cans; that needs a return/escrow flow, out of scope).
Two tests added (test_cancel_returns_to_posted,
test_cancel_only_from_assigned). Caller note: on cancel, the
caller must drop the driver from the active-lots list the 030
gate reads, or the driver stays pinned. The carried-over UI
limitation (static UIs, no live state) is still open.

### SIM RUN 5 — Lots SIM-005A + SIM-005B (2026-11-20)

**Task 067: 2 lots, same block, 1 driver (SIMULATED batch).**
Both lots: 40 cans + 10 plastic, estimated 500c each, depot 480c
each (48 items, 2 rejected each). SEQUENTIAL, not simultaneous:
the 030 gate DENYs a driver with an active lot from taking
another, so driver B completed lot A (full loop to PAYOUT_PAID)
before taking lot B. Payout is computed PER LOT at the 69%
config — and that is a real semantic choice, not bookkeeping:
- Lot A: split_payout(480, 69) = 331/100/49.
- Lot B: split_payout(480, 69) = 331/100/49.
- Per-lot totals: canner 662c, driver 200c, VanCan 98c.
- Splitting the combined 960c ONCE would give 662/201/97 — the
  driver would gain 1c and VanCan lose 1c. Per-lot flooring is
  what the code does (each lot splits separately), and the 1c
  difference proves it matters. Canner share per lot: 331c of
  480c (68.96% realized after flooring; the config is 69%).

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-005A | true | 500c | 480c | 2 items | 480c | 331c | 100c | 49c | None |
| 2026-11-20 | SIM-005B | true | 500c | 480c | 2 items | 480c | 331c | 100c | 49c | None |

**Task 068: SIM RUN 5 FIX.** Run 5 recorded zero breaks (Breaks:
None on both lots), so there was nothing to fix. No code changed,
no new features added. The run confirmed per-lot splitting works
and the 030 sequential constraint held. The carried-over UI
limitation (static UIs, no live state) is still open.

### SIM RUN 6 — Lot SIM-006 (2026-11-20)

**Task 069: odd cents, total 333c (SIMULATED).** A rounding
verification run: the depot receipt totals 333c (not a multiple
of 10c — mixed denominations). Split via split_payout(333, 69),
the same value as test_333c:
- Total: 333c
- Canner (69%): floor(333 * 69 / 100) = floor(229.77) = 229c
- Driver (21%): floor(333 * 21 / 100) = floor(69.93) = 69c
- VanCan (remainder): 333 - 229 - 69 = 35c
- Sum: 229 + 69 + 35 = 333c — exact. The flooring loss
  (0.77 + 0.93 = 1.7c) lands in VanCan's share by design
  (task 043 rule), so the sum always balances.

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-006 | true | 333c | 333c | 0 items | 333c | 229c | 69c | 35c | None |

**Task 070: SIM RUN 6 FIX.** Run 6 recorded zero breaks (Breaks:
None) — the rounding verification passed, floor math + exact sum
worked as designed. No code changed, no new features added. The
carried-over UI limitation (static UIs, no live state) is still
open.

### SIM RUN 7 — Lot SIM-007 (2026-11-20)

**Task 071: large lot, 500 cans (SIMULATED).** 500 cans, 0 plastic,
0 glass = 500 items, estimated 5000c. Depot receipt entered: depot
500 items, rejected 0 items, total 5000c. Split via
split_payout(5000, 69):
- Total: 5000c
- Canner (69%): floor(5000 * 69 / 100) = 3450c
- Driver (21%): floor(5000 * 21 / 100) = 1050c
- VanCan (remainder): 5000 - 3450 - 1050 = 500c
- Sum: 3450 + 1050 + 500 = 5000c — exact.
UI check: the payout pages render totals as plain text in spans
(no width, truncation, or float formatting — nothing to break at
4-digit values); the canner lot card is 300px wide and the values
("500 cans", "5000c") fit as short text. LIMIT: the UI pages are
static stubs showing the hardcoded 1000c example — the 5000c lot
was NOT loaded into the UI and no live browser render was done,
so "doesn't break" is verified at the format level only, not by
rendering. No lot-size limit exists in the code (no
check_lot_size_limit function — nothing gates lot size).

| Date | Lot ID | SIMULATED | Estimated | Depot | Rejected | Total | Canner (69%) | Driver (21%) | VanCan (10%) | Breaks |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 2026-11-20 | SIM-007 | true | 5000c | 5000c | 0 items | 5000c | 3450c | 1050c | 500c | None |

**Task 072: SIM RUN 7 FIX.** Run 7 recorded zero breaks (Breaks:
None) — the 5000c split verified exact and the UI format check
passed. No code changed, no new features added. The carried-over
UI limitation (static UIs, no live state) is still open.

**Task 073: LAST-3-RUNS CHECK.** Verdict: CLEAN — no Sim Run 8.
Runs 5, 6, 7, each checked against the task's four questions:
- 0 payout errors: YES. Every split in runs 5–7 sums exactly
  (run 5: 331/100/49 x2; run 6: 229/69/35; run 7: 3450/1050/500).
  No gate fired wrongly in any run.
- 0 lost lots: YES. All four lots (SIM-005A, SIM-005B, SIM-006,
  SIM-007) are in this log with full state transitions recorded.
  (Run 4's SIM-004 was stuck pre-fix; the 066 Cancel event
  unblocked it, so it is not lost either.)
- 0 double-assignments: YES. The 030 gate DENYs a driver with an
  active lot from taking another; run 5 ran sequentially because
  of it. No lot was assigned to two drivers.
- Canner 69% every time: YES. The config is 69% per lot in every
  run (realized: 68.96% on 480c, 68.77% on 333c, 69.00% on 5000c
  — flooring, by design per task 043).

**Task 074: SIM RUN 8 NOT NEEDED.** The 073 verdict was CLEAN:
runs 5, 6, 7 are 3 clean in a row, so the "3 clean in a row"
condition is already met and no Sim Run 8 is required. No
specific break remains to fix: run 4's cancel break was fixed
at 066, and the carried-over UI limitation (static UIs, no live
state) is a feature gap, not a run break. No code changed.
(Written by the orchestrator in a /tmp clone during the
Nov 20-21 disk outage — the driver could not run while /home
writes were down; this commit is carried to R2 as a bundle.)
