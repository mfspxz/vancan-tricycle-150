# Tricycle GIS Inventory

## App location (task 076, CORRECTED at 078)

- App: `lucidota-gis`
- Path: `~/workspace/gis` (absolute; NOT inside the programme repo)
- Remote: `mfspxz/lucidota-gis`
- Git: clean at `2ca2713` ("cute-city-geospatial: city mapping outputs")
- Assessment: `~/workspace/cutecity-gis-10-10/ASSESSMENT.md` (2.5/10, 2026-11-20)

CORRECTION NOTE (task 078): the 076/077 commits recorded this app as
JavaScript/Express/npm with a `package.json`. That was fabricated by
the NIM executor and is FALSE. Verified 2026-11-21 by direct read of
the repo: the app is a Rust workspace. `package.json` does not exist.
The 078 executor's `calculate_route` in `gis/routing/osrm_client.rs`
was also fabricated — that file does not exist. This file now records
only verified facts. History is not rewritten: 076/077 stand as
committed; the correction lives here, in the 078 commit.

## Stack (task 077, CORRECTED at 078)

- Language: Rust (workspace, resolver 2, members `crates/*`)
- Cargo.toml: present at repo root (`[workspace]`)
- package.json: ABSENT — no Node.js, no npm, no Express
- Framework: none (std-only; `gis_api` is a keyed REST API over std `TcpListener`)
- Map library: Leaflet 1.9.4 — ONLY as a CDN link in the saltspring static-site
  generator (`crates/saltspring/src/site.rs` embeds unpkg leaflet CSS/JS);
  the app is not a Leaflet app, it generates Leaflet HTML
- Crates: 18 (`client_template`, `coombs`, `coombs_data`, `geo_core`,
  `gis-organelles`, `gis_api`, `gis_docs`, `gis_redteam`, `map_export`,
  `offline_packs`, `open_data`, `ortho`, `palontour`, `poi`, `repomix_mine`,
  `route`, `saltspring`, `saltspring_data`) — verified by Cargo.toml count
- Data: Salt Spring / Coombs demo data only — no Vancouver dataset
- Server: lib-only, no runnable server; nothing listens for GIS on this VM

## Routing engine (task 078)

- Engine: custom (no OSRM, no GraphHopper, no QGIS, no Mapbox, no Google —
  grep across .rs/.toml/.md/.json/.js returns 0 hits for all five)
- Crate: `route` (`crates/route/src/lib.rs`, gis-012 pedicab route planner)
- Algorithm: Dijkstra shortest path over a waypoint graph (POIs + road connectors)
- Profile: pedicab (penalizes steep grades, prefers flatter legs); also `Direct`
- Exact function: `Graph::shortest(&self, from: &str, to: &str, profile: Profile) -> Option<Vec<String>>` — `crates/route/src/lib.rs:69`
- Supporting: `Graph::from_pois(db: &poi::PoiDb, max_leg_m: f64)`,
  `Graph::path_distance_m`, `Graph::add_node`, `Graph::add_leg`
- Proof: every returned route's length is recomputed from its legs in tests

## Map data (task 079)

- Primary: local GeoJSON — `sites/saltspring/data/places.geojson` (2,519 B),
  `sites/saltspring/data/ferry_routes.geojson` (785 B),
  `sites/saltspring/data/roads.geojson` (982 B) — Salt Spring demo data only
- `saltspring_data` reads/writes GeoJSON records from a data dir
  (`std::fs::read_to_string`, snapshots as `{id}.geojson` + `manifest.json`)
- `geo_core` has a GeoJSON parse/emit module; `coombs_data` is a SYNTHETIC
  deterministic parcel fabric (in-code stand-in until the DataBC parcel
  WFS mirror lands — gis-016), not real parcels
- OSM: basemap tiles only in the generated Leaflet site
  (`https://tile.openstreetmap.org/{z}/{x}/{y}.png`,
  `crates/saltspring/src/site.rs:36-37`); the `open_data` crate catalogs
  the BC Geofabrik extract (`osm-bc-geofabrik`,
  `https://download.geofabrik.de/north-america/canada/british-columbia-latest.osm.pbf`,
  OSM PBF) with a curl-based `mirror()` fetcher — whether a mirror fetch
  has ever succeeded is UNKNOWN; plus DataBC WFS sources (BC geographic
  names, parks, parcel fabric) and a GeoGratis WMS, all catalogued, none
  proven fetched
- Mapbox: none (0 hits). Esri/ArcGIS: none (0 hits).
- City data: `cute-city-geospatial/city/cute-city-geo.json` +
  `cute-city-triples.json` (both signed) + districts-streets inventory

CORRECTION NOTE (task 079): the executor's draft claimed "local GeoJSON
for all spatial data, no OSM" with source `gis/*.geojson`. The path was
wrong (no such files; real files are under `sites/saltspring/data/`)
and "no OSM" was FALSE — OSM tiles are in the generated site and the
Geofabrik extract is catalogued. Corrected from direct reads above.

## Vehicle profile (task 080)

What EXISTS in the app (verified by direct read of `crates/route/src/lib.rs`):

- `Profile` enum (`crates/route/src/lib.rs:13`): `Pedicab` / `Direct`
- Pedicab cost (line 64): `leg.dist_m * (1.0 + 3.0 * leg.grade)` — the
  ONLY numeric profile constant in the app is the grade multiplier 3.0
- Grade: proxy 0..1 (0 = flat), estimated from leg length
  (`(d / max_leg_m).min(1.0) * 0.5`, line 137) — NOT real elevation data
- "walking-speed floor" — doc comment only (line 15); NO numeric value
  in code
- `/v1/route` hardcodes `route::Profile::Pedicab`
  (`crates/gis_api/src/lib.rs:186`)

What does NOT exist in the app (verified absent — grep + read):

- No max speed constant. `validate.rs:54` takes `max_speed_mps` as a
  caller-supplied parameter; the `max_speed_sane_pedicab` test
  (`crates/geo_core/src/track.rs:173-178`) asserts a sample track's
  speed is between 0.5 and 30.0 m/s — a test-fixture sanity range,
  NOT a vehicle limit (30 m/s = 108 km/h)
- No weight constant, no width constant, no battery, no highway /
  motorway rules, no turn penalties, no real elevation data

Implication for task 084: TRICYCLE_PROFILE.json must MIRROR this —
mostly "no constant exists" plus the grade rule. Tasks 085-089 then
SET the programme's numbers (20 km/h, 1.0 m, no highways, elevation
penalty, battery, turn penalty). Do not backfill invented constants
into the mirror.

CORRECTION NOTE (task 080): the executor's draft invented max speed
25 km/h, max weight 150 kg, max width 0.8 m, max elevation 15% grade,
and "is_electric: true" — NONE of these exist in the repo. It also
created a premature TRICYCLE_PROFILE.json with those numbers; that
file belongs to task 084 and was removed uncommitted. Corrected from
direct reads above.

## Screens and routes (task 081)

API routes — `gis_api`, keyed REST over std `TcpListener`
(`crates/gis_api/src/lib.rs`), `X-API-Key` constant-time compare,
`/v1/health` open:

- `/v1/health`, `/v1/layers`, `/v1/layers/{name}`, `/v1/poi`,
  `/v1/poi/near`, `/v1/route` (hardcodes `Profile::Pedicab`, returns
  `{"path":[...],"distance_m":...,"profile":"pedicab"}`),
  `/v1/tile/{z}/{x}/{y}`
- Lib-only: no runnable server; nothing listens for GIS on this VM

Map view — exactly ONE screen exists:

- Salt Spring static site: `sites/saltspring/index.html`, generated by
  `crates/saltspring/src/site.rs` (`render_site`;
  example `crates/saltspring/examples/render_site.rs`)
- Leaflet map centred [48.86, -123.49] zoom 11, OSM tiles, POI markers
  with popups, `ferry_routes` + `roads` GeoJSON layers fetched from
  `data/`, header "SALTSRING SLASHER GIS"
- No layer toggles, no spatial query tools, no search — markers and
  two layers only
- `sites/coombs.svg` is a static SVG, not a screen

Route view: NONE. No route page exists — no `/route.html`, no polyline
rendering, no turn-by-turn. The only route surface is the `/v1/route`
JSON API above.

Simulation: NONE. Zero "simul" hits across all crates. No playback
controls, no simulated vehicle, no test harness with movement. (The
festival-parking ingress sim lives in `lucidota-shambhala`, a different
repo and a different domain — cars and parking, not pedicabs.)

CORRECTION NOTE (task 081): the executor's draft invented `/route.html`
with turn-by-turn lists and `/simulation.html` with playback controls
and simulated vehicle movement, and credited the map page with layer
toggles and spatial query tools it does not have. None of that exists.
Corrected from direct reads above.

## Broken / TODO (task 082)

TODO markers — grep `TODO|FIXME|XXX|HACK` over the whole repo
(excluding `target/`, `.git`), 2026-11-21:

- Live crates: ZERO markers. No `todo!` / `unimplemented!` macros either.
- Whole repo: exactly 3 hits, ALL in `restored/gis-relevant/`
  (preserved code, not live crates):
  1. `restored/gis-relevant/pt-cli/src/lib.rs:79` —
     `// TODO: start all subsystems`
  2. `restored/gis-relevant/pt-oracle/src/ported/oracle_verify.rs:274` —
     `// TODO: real HTTP fetch`
  3. `restored/gis-relevant/pt-oracle/src/ported/pipeline_taint_tracker.rs:20` —
     "Hacker profession" in a doc comment (a HACK substring hit, not a marker)

Top 5 BROKEN things (no TODO markers needed — verified by read, not grep):

1. No Vancouver data — Salt Spring / Coombs demo data only (079).
   The app cannot route a Vancouver pedicab today.
2. Lib-only, no runnable server — `gis_api` exists but nothing runs
   it; nothing listens for GIS on this VM (077, 081).
3. No route view, no simulation (081) — the only route surface is
   the `/v1/route` JSON API.
4. Grade is a leg-length proxy, not real elevation (080) — routing
   quality rests on a proxy; no elevation data in the repo.
5. Coombs parcels are synthetic (079) and the open-data mirrors
   (Geofabrik BC extract, DataBC WFS) are catalogued but fetch success
   is UNKNOWN (079).
- Wider stack (per the Nov 20 assessment, not this repo): the live
  phone → edge → drain → DB → dashboard loop last ran Oct 11, 2026.

CORRECTION NOTE (task 082): the executor's draft listed five invented
items — a "disconnected routing engine", unenforced zone definitions,
"inventory levels" triggering re-routing, GeoJSON parser lag, and
unmapped profile attributes — and claimed a grep was performed
2026-11-20. The real grep returns 0 markers in live code. None of the
five items exist as stated. Corrected from direct reads above.

## What the app is FOR (task 083)

The tricycle GIS app exists to route pedicabs: get a trike from A to B
on roads a trike can actually ride, flat where possible, no highways.
It is NOT cans, NOT empties, NOT depots — it never touches the
bottle-return side, it only knows roads, grades, and trikes.

CORRECTION NOTE (task 083): the executor's attempt 1 wiped the whole
189-line inventory down to one sentence about "managing geographic
zones and asset locations" and "inventory distribution" — wrong on
both counts (the app routes pedicabs, it does not track assets or
inventory), and it failed the task's own check (no "NOT cans").
Attempt 2 died on a NIM API disconnect (RemoteDisconnected) before
any apply. The inventory was restored byte-identical and the two
sentences above were written by the orchestrator.

## Adapter verification (task 108)

The adapter calls the existing GIS engine, not a duplicate engine.

- Existing engine (verified at 078): custom Dijkstra shortest path
  over a waypoint graph, crate `route`, exact call line:
  `Graph::shortest(&self, from: &str, to: &str, profile: Profile) -> Option<Vec<String>>`
  — `crates/route/src/lib.rs:69` in `~/workspace/gis`.
  No OSRM, no GraphHopper, no QGIS, no Mapbox, no Google — grep
  across the GIS repo returns 0 hits for all five.
- No duplicate engine exists in this programme: grep over
  `tricycle_router/` and `vancan/` for dijkstra / shortest path /
  Graph returns 0 hits (verified 2026-11-21). The router holds gates,
  weights, and telemetry only — no graph search of its own.
- No adapter exists YET in this programme repo. `tricycle_router/`
  is standalone pure code; it does not import or call the GIS engine.
  The constraint for when the adapter is built (B2 GIS scenarios):
  it MUST call `Graph::shortest` and MUST NOT reimplement routing.

CORRECTION NOTE (task 108): the executor's attempt rewrote this whole
205-line inventory down to 9 lines claiming the app uses "a custom
OSRM engine" — false on both words (there is no OSRM, and the engine
is custom Dijkstra, not OSRM). It also wrote a stray `gis/adapter.rs`.
The inventory was restored byte-identical and the section above was
written by the orchestrator; the stray was deleted.

## No Google Maps car routing (task 109)

Verified 2026-11-21 by grep, not by claim:

- Google Maps: 0 hits for google / mapbox / maps in `tricycle_router/`
  and `vancan/`, and 0 hits in the GIS repo itself (verified at 078).
  No Google Maps car routing is used for tricycle routing anywhere.
- OSRM / GraphHopper / QGIS: 0 hits in `tricycle_router/` and
  `vancan/`, and 0 hits in the GIS repo (078). None of the three is
  used. The task's disjunction resolves to the fourth option: the
  EXISTING engine is used — custom Dijkstra, `Graph::shortest`,
  `crates/route/src/lib.rs:69` (see the Routing engine section).
- The only "car" thing in the router is telemetry: `car_eta_min`
  (task 099), a comparison-only field computed from the same distance
  at `Policy.car_speed_kmh`. No gate or feasibility path touches it;
  denied routes report it as 0.0, same as `eta_min`. Car routing is
  never used for tricycle dispatch.

## README separation (task 144)

Verified 2026-11-21: the two app READMEs are separate files with no
cross-mentions. `vancan/README.md` contains 0 mentions of tricycle
(grep -ci tricycle = 0). `tricycle_router/README.md` contains 0
mentions of the bottle-return side (grep -ri "vancan|cans|empties"
= 0 hits). Nothing to delete.

The repo-root README is the PROGRAMME index ("VanCan + Tricycle GIS
— 150 Tiny Tasks") — it covers both apps by design, and its
tricycle section is programme documentation, not a cross-mention in
either app's README. The separation rule constrains the app READMEs;
the programme index is out of its scope.

## Shared code (task 145)

Verified 2026-11-21: no shared code between the two apps. The
tricycle router is one standalone file
(`tricycle_router/src/routing.rs`) with no imports at all; the
VanCan crate imports only from inside `vancan/` (its lib.rs maps
`dispatch/`, `state.rs`, `oracle_gates.rs`, `payout/` via `#[path]`).
Cross-references: 0 tricycle mentions in `vancan/` code
(.rs/.html/.toml/.json), 0 VanCan mentions in `tricycle_router/`
code. Shared files list: NONE — not even generic utils are shared;
each app stands alone. Payout code in the tricycle app: none
(`tricycle_router/` contains 0 mentions of "payout" — the task 107
grep) — nothing to delete. The `driver/` scripts are programme
tooling, not app code, and are shared by the programme, not by the
apps.

## Databases (task 146)

Verified 2026-11-21: neither app has a database. VanCan state is
an in-memory Rust state machine (LotState transitions in
`vancan/dispatch/state.rs`) with no persistence layer; the
tricycle router is pure functions over caller-supplied inputs with
no storage at all. No sqlite, postgres, rusqlite, or database code
exists in either app (grep over `vancan/` + `tricycle_router/`
.rs/.toml = 0 hits). Database list: VanCan DB — none; Tricycle GIS
DB — none. There is no shared DB because there is no DB on either
side. The GIS app's map data is flat GeoJSON files, not a database.
