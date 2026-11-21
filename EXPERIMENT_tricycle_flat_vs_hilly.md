# Experiment: Tricycle Flat vs Hilly

## Hypothesis

For the same stops and the same distance, hilly terrain costs more
battery than flat terrain under the profile's battery model — because
climbing legs drain at the uphill rate (3%/km) instead of the flat
rate (1%/km). Travel time does NOT differ: the model runs the
tricycle at a constant 20 km/h with no grade-speed term, so ETA is
the same either way. The experiment measures the battery delta and
confirms the ETA invariance.

## Method

1. **Stops:** Scenario B's five Ontario St stops (False Creek to QE
   Park approach), 3.441 km total, 74 m gain. Same stops, same
   distances, both runs — only the terrain model differs.
2. **Flat run:** apply the flat battery rate (1%/km) to every leg,
   as if the route were level.
3. **Hilly run:** apply the profile model per leg — climbing legs at
   3%/km, flat/downhill legs at 1%/km (the GIS_SIMULATION.md method).
4. **Measure:** battery used under each model, and ETA under each
   model (20 km/h constant both ways).
5. **Run log:** DOGFOOD_TRICYCLE_LOG.md, experiment 125 entry.

## Result

Run 2026-11-21 over Scenario B's legs (3.441 km, 74 m gain):

| Model | Battery used | ETA |
|---|---|---|
| Flat (1%/km every leg) | 3.44% | 10.3 min |
| Hilly (3%/km climbing, 1%/km flat/downhill) | 8.77% | 10.3 min |
| Delta | +5.33 points (+155% relative) | +0.0 min |

The hypothesis holds on battery and on time exactly as stated:
terrain costs 5.33 extra points of battery for the same stops, and
ETA does not move because the model has no grade-speed term.

## Keep / Kill

- **KEEP the per-leg terrain-aware battery model.** It changes the
  answer by 5.33 points on a 3.4 km route — a quarter of the 20%
  swap threshold. A flat-rate-only model would understate drain on
  hilly routes by 155% and could strand a trike that the model said
  was fine.
- **KILL the idea that this model says anything about grade and
  time.** ETA is identical under both models because no grade-speed
  term exists — not because grades don't slow a real trike. Do not
  add a slowdown constant without measured data; inventing one would
  be fabrication. The ETA invariance is a recorded model limit.

## Correction note

The committed version of this file (task 124) described two invented
5 km corridors, 100 simulated trips, and pre-written results
("prediction error < 5% / > 25%") with a pre-written KEEP decision —
none of it run, none of it grounded in the scenarios. Replaced above
with the real design: Scenario B's stops, two battery models, one
measured delta. The committed version stands in history; the
correction lives here.
