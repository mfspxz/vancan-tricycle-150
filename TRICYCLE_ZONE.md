# Tricycle Zone Definitions

Which streets a tricycle may ride, and which are car-only. Based on
the simulation scenarios and the City of Vancouver's official open
data (bikeways: 3,774 segments, 130 named bikeways; public streets:
17,073 features — pulled 2026-11-21), not on invented names.

## Rules (from TRICYCLE_PROFILE.json)

- **Tricycle-OK:** roads a trike can actually ride — bikeways and
  residential streets, max speed 20 km/h, no road with a speed limit
  over 60 km/h unless it has a bike lane.
- **Car-only:** highways and motorways (profile `forbidden_features`),
  and any road over 60 km/h without a bike lane.

## Tricycle-OK streets (real, from CoV data)

| Bikeway / street | CoV segments | Why it is here |
|---|---|---|
| Ontario | 109 | Scenario B's corridor (False Creek to QE Park) |
| Seaside | 121 | Scenario A's corridor (Coal Harbour waterfront) |
| Adanac | 65 | Downtown east-west bikeway |
| 10th Ave | 68 | Downtown east-west bikeway |
| Heather | 109 | North-south bikeway, west side |
| Yukon | 65 | North-south bikeway, west side |

The full tricycle-OK set is the 130 named bikeways in the CoV
bikeways dataset (3,774 segments). Residential streets (13,172 in
the CoV public-streets data) are tricycle-OK by default under the
profile: no highway, speed limit 60 or under. The fastest speed
limit on any CoV bikeway segment is 60 km/h — no bikeway in the
data exceeds the profile's limit.

## Car-only streets (real, from CoV data)

| Street | CoV street use | Why car-only |
|---|---|---|
| Grandview Hwy (N/S) | Arterial / Secondary Arterial | Highway — profile forbids highways |
| Trans Canada Hwy (3400 block) | Residential (in the data) | Highway — profile forbids highways |
| Lougheed Hwy (3400 block) | Arterial | Highway — profile forbids highways |

Granville Bridge is an Arterial in the CoV data, not a highway;
whether a trike may cross it is a policy call, not a data call —
the profile does not forbid it, so it is NOT listed car-only here.

## Simulation hubs

One hub is used in the simulation: the hub from Scenario C.

| Hub | Latitude | Longitude | Hours |
|---|---|---|---|
| Hub C | 49.2827 | -123.1207 | NOT SPECIFIED — the simulation defines no operating hours |

## Correction note

The committed version of this file (tasks 116/117) listed invented
street names ("Residential Loop A", "Main Arterial Way", "Central
Expressway") and five hubs in Portland, Oregon with invented hours.
All of it is replaced above with CoV data and the one real hub.
The committed version stands in history; the correction lives here.
