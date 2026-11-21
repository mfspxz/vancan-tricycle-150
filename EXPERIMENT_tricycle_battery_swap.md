# Experiment: Tricycle Battery Swap Threshold

## Hypothesis
A battery swap trigger at 20% remaining capacity prevents a trike
from starting a dispatch it cannot finish: when the battery is below
20% and the next route is longer than the swap distance (5 km), the
router's energy gate denies the dispatch with SWAP_REQUIRED, and a
swap (battery reset to 100%) is what lets the work continue.

## Method
1. **Route:** Scenario C twice, back to back — two consecutive
   7.148 km tours, 14.296 km total, 24.94% drain under the profile
   model (12.47% per tour, GIS_SIMULATION.md).
2. **Start:** 25% battery. Tour 1 drains 12.47%, leaving 12.53% —
   below the 20% swap threshold.
3. **No-swap run:** dispatch tour 2 at 12.53% and see what the
   energy gate does (battery 12.53% < 20%, distance 7.148 km > 5 km).
4. **Swap run:** swap at the hub between tours (battery reset to
   100% — a swap replaces the battery; stated as the model's
   assumption, not a measured fact), then dispatch tour 2.
5. **Measure:** whether each run completes both tours, and what the
   gate says at each dispatch.

## Run (task 128)

Run 2026-11-21, computed from the Scenario C simulation numbers:

| Run | Start | Tour 1 (7.148 km, 12.47%) | Between tours | Tour 2 dispatch | Outcome |
|---|---|---|---|---|---|
| No swap | 25% | Completes, ends 12.53% | Nothing | DENIED — energy gate fires (12.53% < 20% swap threshold, 7.148 km > 5 km swap distance), reason SWAP_REQUIRED | Run FAILS at the second dispatch |
| Swap at hub | 25% | Completes, ends 12.53% | Swap, reset to 100% | ALLOWED — 100% > 20% | Tour 2 completes, ends 87.53%. Run SUCCEEDS |

Does the swap save the run? Yes — but not by rescuing a dying
trike mid-route. Tour 1 completes either way (25% covers one tour's
12.47% drain with margin). The swap saves the run at the DISPATCH
boundary: without it, the energy gate refuses the second tour; with
it, the second tour runs. The gate catches the problem before the
wheels turn, which is the point of the gate.

Note on scope: a single scenario never needs a swap from a 25%
start — the longest single tour (C, 12.47%) fits inside 25% with
12.53 points to spare. The swap question only bites on multi-tour
shifts, which is what this experiment runs.

## Result

The swap saves the run. From a 25% start over two consecutive
Scenario C tours (14.296 km, 24.94% total drain): tour 1 completes
either way, ending at 12.53%. Without a swap, the second tour is
never dispatched — the energy gate denies it (12.53% < 20% swap
threshold, 7.148 km > 5 km swap distance) with SWAP_REQUIRED. With
a hub swap between tours (reset to 100%), the second tour runs and
completes at 87.53%. The hypothesis holds: the 20% trigger keeps the
trike out of a dispatch it cannot finish, and the gate fires exactly
where it should — at the dispatch boundary, before the wheels turn.

## Keep/Kill

- **KEEP the 20% swap threshold and the energy gate's deny.** The
  gate fired on the exact condition it exists for (low battery +
  long next route) and the swap cleared it. No false positive, no
  missed catch.
- **KILL the mid-route swap stop as the default shape.** The run
  shows the swap belongs at the hub BETWEEN dispatches, not as a
  detour mid-tour: the gate catches the problem at dispatch time,
  so no mid-route rescue is needed. A mid-tour swap stop would be a
  new feature for a problem the gate already solves.

## Correction note

The committed 127 version's method ("monitor depletion rates during
standard GIS data collection runs") described no runnable experiment
and named no route, no start charge, and no gate. Replaced above
with the real design: Scenario C twice, 25% start, the energy gate's
own terms. The hypothesis is unchanged. The 128 attempt-1 executor
draft (never committed) rewrote the dogfood log with a fabricated
5%/km drain rate and an invented 10 km route; it was discarded and
the log restored byte-identical.
