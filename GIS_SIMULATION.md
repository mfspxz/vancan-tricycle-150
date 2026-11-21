# GIS Simulation — Scenarios A, B, C

Computed 2026-11-21 from the scenario GeoJSON files in `gis/`.
All numbers below are computed, not asserted — the script is
`/tmp/sim-compute.py` (run 2026-11-21; inputs are the three GeoJSON
files plus the contour elevations listed here).

Revised after the task 122 fixes (see the Re-run Log at the end):
Scenario A respread from one block to the Coal Harbour waterfront,
Scenario C reordered nearest-neighbor from the hub, and the router's
distance formula corrected to match this simulation.

## Method

- **Leg distance:** equirectangular straight line between consecutive
  stops (1 deg lat = 111 km, 1 deg lon at 49N = 72.8 km). Straight-line
  legs, NOT road-routed distance. The router's distance formula is the
  same equirectangular computation (corrected from Manhattan x 111
  km/deg at task 122 — Manhattan overstated east-west legs by ~52%);
  the simulation and the router now agree.
- **Leg order:** file order. Scenario C's file order IS the
  nearest-neighbor tour from the hub (reordered at task 122); A and B
  run in their committed order.
- **Elevations:** City of Vancouver 2-metre contour lines (official open
  data, pulled 2026-11-21). Each point's elevation is its nearest
  contour vertex's elevation. Scenario B carries its elevations in the
  GeoJSON file; A and C elevations were measured in the same lookup run
  and are listed per leg below.
- **Speeds:** tricycle 20 km/h (profile max_speed_kmh), car 50 km/h
  (the router test fixture's car_speed_kmh — a fixture value, not a
  measured car speed).
- **Battery:** profile model applied per leg — climbing legs at the
  uphill rate (3%/km), flat/downhill legs at the flat rate (1%/km).
- **Highway:** 0 in every scenario. All stops are on Vancouver city
  streets; no stop sits on a highway and no straight-line leg follows
  one. (Verified by location, not by routing — the legs are not routed.)

## Summary

| Scenario | Distance | Tricycle ETA | Car ETA | Elevation gain | Battery used | Highway | Legs grade >10% | Max grade |
|----------|----------|--------------|---------|----------------|--------------|---------|-----------------|-----------|
| A flat Coal Harbour, 5 stops | 1.456 km | 4.4 min | 1.7 min | 0 m | 1.46% | 0 | 0 | +0.0% |
| B hilly Ontario St, 5 stops | 3.441 km | 10.3 min | 4.1 min | 74 m | 8.77% | 0 | 0 | +4.5% |
| C mixed, 10 stops + hub | 7.148 km | 21.4 min | 8.6 min | 52 m | 12.47% | 0 | 0 | +2.6% |

## Honest ETA Analysis (task 115)

In all scenarios, the tricycle ETA is more than 2x the car ETA:
- Scenario A: 4.4 / 1.7 = 2.59x
- Scenario B: 10.3 / 4.1 = 2.51x
- Scenario C: 21.4 / 8.6 = 2.49x

This is a speed-ratio artifact, not a routing failure: the model
runs the tricycle at a constant 20 km/h and the car at a constant
50 km/h, so every ETA ratio sits near 50/20 = 2.5x regardless of
the route. Logged honestly per the task: adjust the zone, not the
physics — the speeds are the profile's values, not something to tune
until the ratio looks better.

## Car vs Tricycle ETA (task 121)

| Scenario | Car ETA | Tricycle ETA | Difference |
|----------|---------|--------------|------------|
| A flat Coal Harbour | 1.7 min | 4.4 min | +2.7 min tricycle |
| B hilly Ontario St | 4.1 min | 10.3 min | +6.2 min tricycle |
| C mixed | 8.6 min | 21.4 min | +12.8 min tricycle |

The tricycle is slower on every scenario because it runs at 20 km/h
against the car's 50 km/h fixture speed. The car ETA is
comparison-only telemetry (task 099): no gate or feasibility path in
the router uses it, and no route is ever dispatched by car time.

## Scenario A — flat, Coal Harbour waterfront, 5 stops

Points: Coal Harbour waterfront at lat 49.2900, running 1.456 km
east-west. Elevations all read 2 m (nearest contour 4–361 m away —
flat ground, contours sparse; the east-end readings are weak but all
five agree). Flat claim SUPPORTED: zero elevation change across all
five stops at 2 m contour resolution.

| Leg | From -> To | Distance | Elev | Grade | Drain |
|-----|-----------|----------|------|-------|-------|
| 1 | Coal Harbour Stop 1 -> 2 | 313 m | 2->2 m | +0.0% | 1%/km |
| 2 | Coal Harbour Stop 2 -> 3 | 415 m | 2->2 m | +0.0% | 1%/km |
| 3 | Coal Harbour Stop 3 -> 4 | 364 m | 2->2 m | +0.0% | 1%/km |
| 4 | Coal Harbour Stop 4 -> 5 | 364 m | 2->2 m | +0.0% | 1%/km |

Provenance: respread at task 122. The original five stops spanned
one Gastown block (0.372 km total) — toy-scale, not a real route.
The new stops run the Coal Harbour waterfront (Seaside bikeway
corridor), still flat, still 5 stops, now a real 1.456 km route.
Stop coordinates hand-picked, not sourced from CoV data; the
flatness is measured from contours, not assumed.

## Scenario B — hilly, Ontario St, 5 stops

Points: Ontario St from the False Creek seawall south to the Queen
Elizabeth Park approach. A real climb: 4 m to 78 m, 74 m total gain.
No leg exceeds 10% — the steepest is the False Creek to Broadway
leg at +4.5%. Vancouver's Ontario climb is steady, not steep; the
>10% column exists to catch steep legs, and this route has none.

| Leg | From -> To | Distance | Elev | Grade | Drain |
|-----|-----------|----------|------|-------|-------|
| 1 | False Creek seawall -> Broadway | 888 m | 4->44 m | +4.5% | 3%/km |
| 2 | Broadway -> 16th Ave | 888 m | 44->58 m | +1.6% | 3%/km |
| 3 | 16th Ave -> 30th Ave | 888 m | 58->78 m | +2.3% | 3%/km |
| 4 | 30th Ave -> 37th Ave (QE Park approach) | 777 m | 78->78 m | +0.0% | 1%/km |

Provenance: rebuilt by the orchestrator. The committed version's
points were in Portland, Oregon, its elevations were invented, and
its start point was labelled a depot. The rebuilt points are on
Ontario St, Vancouver, with elevations measured from CoV 2 m
contours (nearest vertex 9–73 m away per point; see the GeoJSON).

## Scenario C — mixed, 10 stops + hub

Points: downtown grid, hub at Gastown plus ten stops. Elevations
range 2 m (near the water, Coal Harbour side) to 44 m (west end) —
genuinely mixed terrain, 52 m total gain. No leg exceeds 10%.

Stops run in nearest-neighbor order from the hub (task 122 fix):
Hub, 1, 5, 3, 8, 4, 6, 2, 7, 9, 10. Same 11 points, no point moved.

| Leg | From -> To | Distance | Elev | Grade | Drain |
|-----|-----------|----------|------|-------|-------|
| 1 | Hub C -> Stop 1 | 404 m | 28->34 m | +1.5% | 3%/km |
| 2 | Stop 1 -> Stop 5 | 445 m | 34->44 m | +2.2% | 3%/km |
| 3 | Stop 5 -> Stop 3 | 472 m | 44->32 m | -2.5% | 1%/km |
| 4 | Stop 3 -> Stop 8 | 637 m | 32->8 m | -3.8% | 1%/km |
| 5 | Stop 8 -> Stop 4 | 693 m | 8->26 m | +2.6% | 3%/km |
| 6 | Stop 4 -> Stop 6 | 472 m | 26->14 m | -2.5% | 1%/km |
| 7 | Stop 6 -> Stop 2 | 445 m | 14->22 m | +1.8% | 3%/km |
| 8 | Stop 2 -> Stop 7 | 693 m | 22->2 m | -2.9% | 1%/km |
| 9 | Stop 7 -> Stop 9 | 677 m | 2->12 m | +1.5% | 3%/km |
| 10 | Stop 9 -> Stop 10 | 2212 m | 12->4 m | -0.4% | 1%/km |

Honest order note: nearest-neighbor cut the tour from 12.162 km to
7.148 km (-41%), but it leaves the far corner (Stop 10) for last —
the 2.2 km final leg is the algorithm's known weakness, not a data
error. Total elevation gain rose from 44 m to 52 m under the new
order: nearest-neighbor minimizes distance, not climb.

Provenance: stop coordinates hand-picked (committed as task 113),
not sourced from CoV data. They are real downtown Vancouver
locations; elevations measured from contours as for A.

## Re-run Log (task 123)

Re-ran all three scenarios after the task 122 fixes, 2026-11-21.
The fixes: (1) Scenario C reordered nearest-neighbor from the hub;
(2) Scenario A respread from one block to the Coal Harbour
waterfront; (3) the router's distance formula corrected from
Manhattan x 111 to equirectangular (tests 41/41 green after three
expected-value updates — the old values asserted the buggy formula).

| Scenario | Before | After | Verdict |
|----------|--------|-------|---------|
| A | 0.372 km, 1.1 min tri, 0.37% battery | 1.456 km, 4.4 min tri, 1.46% battery | Changed by design — the route is longer because it is a real route now, not because the trike got slower. Flatness unchanged (0 m gain). |
| B | 3.441 km, 10.3 min tri, 8.77% battery | 3.441 km, 10.3 min tri, 8.77% battery | Unchanged — no fix touched B. |
| C | 12.162 km, 36.5 min tri, 23.99% battery | 7.148 km, 21.4 min tri, 12.47% battery | IMPROVEMENT CONFIRMED: -41% distance, -41% ETA, -48% battery. Same 11 points. |

No revert needed: every change moved its number in the intended
direction or left it unchanged.

## Verification (task 130)

2026-11-21: all GIS files checked for the banned words — cans,
empties, depots, canners (plural forms, case-insensitive, over the
whole `gis/` directory). Result: 0 hits across all 6 GeoJSON files
(scenario A/B/C + route A/B/C). Nothing to delete. The one
contamination in B2's history — the committed Scenario B whose start
point was labelled a depot — was removed at task 112 when the file
was rebuilt; no trace of it remains in `gis/`.
