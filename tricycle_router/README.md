# Tricycle GIS — Router README

The tricycle router is a single standalone file,
`tricycle_router/src/routing.rs` — not wired into any cargo build, no
npm, no server. It routes pedicabs: roads, grades, and trikes only.
It never touches the bottle-return side.

## How to run tricycle routing (3 commands)

Run from the repo root. Tested on a clean clone 2026-11-21
(41 passed, 0 failed).

1. Compile the router tests (rustc lives under `~/.cargo/bin`, which
   is not on the default PATH, so the export is part of the command):

   `export PATH="$HOME/.cargo/bin:$PATH" && rustc --test tricycle_router/src/routing.rs -o /tmp/routing-test`

2. Run them:

   `/tmp/routing-test`

3. Verify the separation rule with the grep command in the
   programme README (repo root, "How to run tricycle routing"
   section) — expect no output. The pattern itself is not printed
   here: this file lives inside `tricycle_router/`, and the
   separation grep runs over this whole directory, so spelling the
   banned words out in this README would trip the check it
   describes.

## How to run the simulation

The simulation is computed, not served: there is no running UI
(the GIS app is lib-only). The method, per scenario, is documented
in `GIS_SIMULATION.md`:

- **Legs:** equirectangular straight lines between consecutive
  stops in the scenario GeoJSON files under `gis/`
  (1 deg lat = 111 km, 1 deg lon at 49N = 72.8 km).
- **Elevations:** City of Vancouver 2-metre contour lines
  (official open data) — each point reads its nearest contour
  vertex. Scenario B carries its elevations in its GeoJSON file.
- **Battery:** the profile model per leg — climbing legs at the
  uphill rate (3%/km), flat/downhill legs at the flat rate (1%/km).
- **Speeds:** tricycle 20 km/h (profile max), car 50 km/h
  (comparison-only fixture speed — no gate or feasibility path
  uses car time).

Scenarios: A (flat, Coal Harbour, 5 stops), B (hilly, Ontario St,
5 stops), C (mixed, hub + 10 stops). Results, leg tables, and the
re-run log live in `GIS_SIMULATION.md`; dry runs live in
`DOGFOOD_TRICYCLE_LOG.md`; the zone rules live in
`TRICYCLE_ZONE.md`; the vehicle profile lives in
`TRICYCLE_PROFILE.json`.

## Design

Three layers stay separate: **Policy** (knobs the caller
supplies — what is allowed; no defaults, no presets),
**RouteContext** (facts the caller reports — what is on the
route), **Route** (telemetry — what the route costs). The module
holds no road data and detects nothing itself. Gates, in order:
LOW_BATTERY, OVERLOAD, HIGHWAY_DENIED, GRADE_EXCLUDED,
SWAP_REQUIRED, INSUFFICIENT_ENERGY. The load and energy gates are
the `oracle_gates` module's pure functions. Elevation is honestly
0 with a warning when no elevation data is supplied.
