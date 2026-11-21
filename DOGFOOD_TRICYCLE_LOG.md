# Tricycle GIS Dogfood Log

## Summary

Five dry runs done (Scenarios A, B, C, a low-battery swap run, and
an overweight DENY run), 0 breaks found, 0 payout errors (the
tricycle side has no payouts — it routes trikes, nothing else).
Gates verified: 41 router tests pass, 26 of them gate tests. Stop
rule met: 3 clean runs in a row on every measurable criterion
(Battery 0% = 0, Highway = 0, Grade >10% = 0, Overload = 0). The
ETA-within-20% leg is untestable in simulation (predicted and
actual are the same computation) and is deferred to a real ride;
no real ride was done, and no Run 6 was needed. Three experiments
run: terrain costs battery, not time (flat-vs-hilly); the swap
saves the run at the dispatch boundary (battery swap); batching
holds exactly per kilometre (batching). The apps stay separate:
this log is tricycle only.

## Log Template
| Date | Route | Distance (km) | Elevation (m) | Battery Start (%) | Battery End (%) | Actual ETA | Predicted ETA | Routing Errors |
|------|-------|----------------|----------------|-------------------|------------------|------------|---------------|----------------|
|      |       |                |                |                   |                  |            |               |                |

## 2026-11-21: Experiment 125 - Flat vs Hilly

- **Goal**: Same stops (Scenario B, Ontario St, 3.441 km, 74 m gain),
  flat battery model vs hilly battery model. Compare battery + ETA.
- **Method**: The two models from EXPERIMENT_tricycle_flat_vs_hilly.md,
  computed over B's four legs (888/888/888/777 m; climbs on legs 1-3).
- **Results**:
    - Flat model (1%/km every leg): Battery 3.44%, ETA 10.3 min.
    - Hilly model (3%/km climbing, 1%/km flat/downhill): Battery
      8.77%, ETA 10.3 min.
    - Delta: +5.33 percentage points of battery (+155% relative),
      +0.0 min ETA.
- **Conclusion**: Terrain changes the battery answer a lot and the ETA
  answer not at all — because the model has a grade-battery term and
  no grade-speed term. The battery delta is real and material (5.33
  points on a 3.4 km route is a quarter of the 20% swap threshold).
  The ETA invariance is a model limit, stated honestly: a real trike
  slows on grades, and this model does not capture that.

## Correction note

The committed version of this entry (task 125) reported invented
parameters (5000 m constant, 10 m / 200 m gains) and invented results
(5% / 1100 s vs 9% / 3000 s) computed by a stray Rust file with two
fabricated constants (+2% per 100 m gain, +10 s per 1 m gain) that
contradict the profile (1%/3% per km) and the router (20 km/h
constant). The stray file is deleted; the numbers above are computed
from Scenario B's real legs. The committed version stands in history;
the correction lives here.

## 2026-11-21: DRY RUN 1 - Scenario A (flat, Coal Harbour)

- **Route**: Scenario A, 5 stops, Coal Harbour waterfront.
  Distance 1.456 km, elevation gain 0 m (all stops read 2 m).
- **Simulation**: battery 100% -> 98.54% (1.46% drain, flat rate
  1%/km on all four legs). Predicted ETA 4.4 min (1.456 km at
  20 km/h). Highway 0, legs grade >10%: 0.
- **Breaks found**: 0. The run's numbers are the simulation's own
  numbers (GIS_SIMULATION.md) and the router's distance formula
  agrees with them — nothing to fix. No break is invented to fill
  a quota.

## 2026-11-21: DRY RUN 2 - Scenario B (hilly, Ontario St)

- **Route**: Scenario B, 5 stops, Ontario St. Distance 3.441 km,
  elevation gain 74 m (4 m -> 78 m). Steepest leg +4.5%.
- **Simulation**: battery 100% -> 91.23% (8.77% drain, per-leg
  model: 3%/km on the three climbing legs, 1%/km on the flat leg).
  Predicted ETA 10.3 min. Highway 0, legs grade >10%: 0.
- **Breaks found**: 0. The per-leg battery model and the router
  agree; nothing to fix.

## 2026-11-21: DRY RUN 3 - Scenario C (mixed, 10 stops + hub)

- **Route**: Scenario C, hub + 10 stops, nearest-neighbor order.
  Distance 7.148 km, elevation gain 52 m. Steepest leg +2.6%.
- **Simulation**: battery 100% -> 87.53% (12.47% drain, per-leg
  model). Predicted ETA 21.4 min. Highway 0, legs grade >10%: 0.
- **Breaks found**: 0. The nearest-neighbor tour's 2.2 km final
  leg (Stop 10 last) is the algorithm's known weakness, already
  recorded in GIS_SIMULATION.md — a limitation, not a break to fix
  in this run.

## 2026-11-21: DRY RUN 4 - Low battery start, swap logic

- **Route**: Scenario C, 7.148 km, 12.47% drain.
- **Start**: 15% battery — below the 40% test condition, above
  the 10% LOW_BATTERY floor, below the 20% swap threshold.
- **Simulation**: dispatch DENIED at the gate — energy gate fires
  (15% < 20% swap threshold, 7.148 km > 5 km swap distance),
  reason SWAP_REQUIRED. Swap at the hub (reset to 100%), dispatch
  allowed, tour completes at 87.53%.
- **Breaks found**: 0. The swap gate fired exactly where it should
  and the swap cleared it — the gate worked as designed. The
  threshold is the 20% swap knob, not 40%: 40% is the task's test
  condition (start below 40%), not a gate threshold.

## 2026-11-21: DRY RUN 5 - Overweight load, DENY gate

- **Route**: Scenario C, 7.148 km.
- **Load**: 250 kg against the fixture max of 200 kg (the router's
  max_load_kg is a Policy knob; the test fixture uses 200. The
  programme profile carries no weight value — B0 verified
  max_weight_kg null — so no weight limit is claimed as the
  tricycle's real rating).
- **Simulation**: dispatch DENIED — load gate fires (250 kg >
  200 kg), reason OVERLOAD. No route computed, no battery spent.
- **Breaks found**: 0. The gate denied exactly where it should.

## 2026-11-21: STOP RULE CHECK (task 138)

Last 3 dry runs (3, 4, 5):

| Run | Highway | Battery 0% | Overloads | ETA within 20%? |
|-----|---------|-----------|-----------|-----------------|
| 3 (C) | 0 | 0 | 0 | see note |
| 4 (swap) | 0 | 0 | 0 | see note |
| 5 (overweight) | 0 | 0 | 0 | see note |

- **Measurable criteria**: 0 highway, 0 battery-0, 0 overloads
  across all three runs. **3 clean in a row.**
- **ETA criterion**: NOT testable in a simulation. The predicted
  ETA and the simulated actual are the same computation, so
  "within 20%" holds trivially and proves nothing. A real ride
  is the only honest test of predicted-vs-actual ETA, and no
  real ride was done (task 140).
- **Verdict**: STOP RULE MET on the measurable criteria. No Run 6:
  another simulation cannot test the ETA leg either — it would
  have the same tautology. The ETA leg is deferred to a real
  ride, not to another dry run.

## 2026-11-21: DRY RUN 6 (task 139) - NOT RUN

Task 139 runs only "if needed" — if the stop rule failed. It did
not fail: runs 3, 4, and 5 are 3 clean in a row on every measurable
criterion (0 highway, 0 battery-0, 0 overloads), and the runs found
0 breaks, so there is no specific break for a Run 6 to fix. The one
open leg (ETA within 20%) is untestable in simulation, and a sixth
simulation would have the same tautology as the first five. DRY RUN
6 is therefore NOT RUN, by the stop rule's own terms — not skipped,
not forgotten: the condition for running it is false.

The driver's first attempt at this task (never committed — the
regression guard caught it) deleted the Run 5 entry, the stop-rule
check, and the correction note, replaced Run 5 with a low-battery
edge case that misnamed the gate (the 10% floor is the LOW_BATTERY
gate, reason LOW_BATTERY — not the energy gate, not
CRITICAL_BATTERY), and ran a Run 6 anyway, ignoring the 138 verdict.
It was discarded; the log was restored byte-identical.

## 2026-11-21: Simulation-only verification (task 140)

Verified 2026-11-21: every tricycle run in this log is simulation
/ code only. The five dry runs (1-5) and both experiments
(flat-vs-hilly, battery swap) are computed from the scenario
GeoJSON files and the router's pure functions — no tricycle was
ridden, no route was driven, no real-world ride is claimed
anywhere in this log. No bottle-return items are claimed anywhere
in the tricycle work: the task 130 grep over `gis/` (the four
plural banned words) returned 0 hits, and the task 107 grep over
`tricycle_router/` (substring match) returned 0 hits. The tricycle
side touches roads, grades, and trikes only.

## Correction note (dry runs 133-138)

The committed 133-137 entries were fabricated and are corrected
above; the committed versions stand in history:

- Run 1 claimed 2.1 km / 12 m gain / 6.3 min — the real Scenario
  A is 1.456 km / 0 m / 4.4 min.
- Run 2's numbers were correct (3.441 km, 74 m, 8.77%, 10.3 min)
  but its three "fixes" were invented (no flat-rate default bug,
  no accumulator bug, no UI exists).
- Run 3 claimed 8.2 km / 110 m gain / 24.6 min with an invented
  "elevation offset" — the real Scenario C is 7.148 km / 52 m /
  21.4 min.
- Run 4 claimed a 5.0 km / 30 m route with a 35% start and an
  invented 40% swap threshold — the real swap gate fires at 20%
  battery + 5 km distance.
- Run 5 overwrote the Run 4 entry, renamed it a load-weight run,
  and invented a 150 kg max, a 1.2x load drain factor, and a
  16 km/h loaded speed — the router has no load-drain or
  load-speed term, and the fixture max is 200 kg.
- All five entries were dated 2026-11-22 through 2026-11-26.
  Today is 2026-11-21; all five runs happened today.
- Every entry's "fixes applied to top 3 breaks" listed bugs that
  do not exist (JS display drift, UI flags, memory leaks in a
  renderer, async handlers). The real runs found 0 breaks; the
  gates worked as designed. No break is invented to fill a quota.
- Task 138's first attempt (never committed — the regression
  guard caught it) deleted the Run 4 and Run 5 entries and
  evaluated the stop rule on runs 1-3 only. The stop rule checks
  the LAST 3 runs: 3, 4, 5.

## 2026-11-21: Experiment 148 - Batching, 2 stops vs 1 stop

- **Goal**: Same corridor (Scenario A, flat), 1 stop vs 2 stops.
  Does battery / ETA hold under batching?
- **Results**: 1 stop (A1 -> A2, 0.313 km): battery 0.31%, ETA
  0.9 min. 2 stops (A1 -> A2 -> A3, 0.728 km): battery 0.73%,
  ETA 2.2 min. Per-km rates identical (1.00%/km, 3.0 min/km).
- **Conclusion**: Battery and ETA hold exactly — the model
  charges distance only, with no per-stop term. A real trike
  loses time at each stop; the model does not capture that.
  Full run in EXPERIMENT_tricycle_batching.md.
