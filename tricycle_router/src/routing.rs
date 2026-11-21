//! tricycle_router — deterministic pedicab routing.
//! Pure function: no LLM, no time, no randomness, no I/O.
//! Policy is an input, not a baked-in rule: every limit is a knob the
//! caller supplies. No presets live here; groupings get invented later.
//! Telemetry (distance, eta, elevation, battery, warnings) is reported
//! on every route; policy decides what is allowed.
//! Three layers stay separate: Policy (knobs: what is allowed),
//! RouteContext (facts: what is on the route), Route (telemetry: what
//! the route costs).

/// Policy knobs for one routing call. Every field is required — there is
/// no preset and no default grouping. The caller supplies each value.
#[derive(Debug, Clone, PartialEq)]
pub struct Policy {
    /// Minimum battery pct to start a route. Below this, DENY.
    pub min_battery_pct: u32,
    /// Maximum load in kg. Above this, DENY.
    pub max_load_kg: u32,
    /// Battery pct below which a long trip requires a swap or charging
    /// stop. The energy gate fires only when battery is below this AND
    /// distance is above swap_distance_km.
    pub swap_battery_pct: u32,
    /// Distance in km above which a low battery requires a swap or
    /// charging stop. Short trips on a low battery are allowed.
    pub swap_distance_km: f64,
    /// Battery drain pct per km on flat ground.
    pub drain_per_km_flat_pct: f64,
    /// Battery drain pct per km uphill.
    pub drain_per_km_uphill_pct: f64,
    /// Cruise speed km/h used for the eta estimate.
    pub cruise_speed_kmh: f64,
    /// Car speed km/h used ONLY for the comparison eta (car_eta_min).
    /// Car routing is never used for tricycle dispatch; this knob
    /// exists so the caller logs car_eta vs tricycle_eta.
    pub car_speed_kmh: f64,
    /// When true, any route containing a highway is DENYed. When false,
    /// highways pass through unfiltered. The knob, not the module,
    /// decides.
    pub forbid_highways: bool,
    /// Maximum grade pct. A route steeper than this is excluded when an
    /// alternative exists; when none exists, the route is kept and the
    /// breach is logged as a warning.
    pub max_grade_pct: f64,
    /// Segment weight multiplier for bike lane segments. Below 1.0
    /// prefers bike lanes; 1.0 is neutral.
    pub bike_lane_weight: f64,
    /// Extra segment weight per 1% of grade. Above 0 prefers flat.
    pub grade_weight_per_pct: f64,
    /// Segment weight multiplier for rough paved surfaces.
    pub rough_paved_weight: f64,
    /// Segment weight multiplier for gravel surfaces.
    pub gravel_weight: f64,
    /// Segment weight multiplier for dirt surfaces.
    pub dirt_weight: f64,
    /// Segment weight multiplier for pedestrian-only segments.
    pub pedestrian_only_weight: f64,
}

/// Facts about the route under evaluation, supplied by the caller.
/// This module holds no road-network data, so it does not detect
/// highways or grades itself: the caller reports what is on the route
/// and the policy decides what to do with it. Wiring real road data in
/// (City of Vancouver roads dataset) turns these reports into lookups;
/// the gates stay the same.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteContext {
    /// True when the route contains at least one highway segment.
    pub contains_highway: bool,
    /// Steepest grade pct on the route, as reported by the caller.
    pub max_grade_pct: f64,
    /// True when a flatter alternative route exists.
    pub alternative_exists: bool,
}

/// Surface of one road segment, as reported by the caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Surface {
    SmoothPaved,
    RoughPaved,
    Gravel,
    Dirt,
}

/// Lane type of one road segment, as reported by the caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lane {
    BikeLane,
    SharedRoad,
    PedestrianOnly,
}

/// One road segment: the unit edge_weight scores. Length in metres,
/// grade in pct (absolute value is used), surface and lane as reported.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub length_m: f64,
    pub grade_pct: f64,
    pub surface: Surface,
    pub lane: Lane,
}

/// Segment weight: lower is more preferred. Length is the base; the
/// policy knobs scale it — bike lane segments, flat ground, and smooth
/// paved surfaces all score lower when their knobs say so. Smooth
/// paved is the reference surface at weight 1.0. This is a standalone
/// pure function: route_tricycle holds no segments yet, so it does not
/// call edge_weight — the graph routing that scores real segments will.
pub fn edge_weight(edge: &Edge, policy: &Policy) -> f64 {
    let mut weight = edge.length_m;
    // Prefer bike lane segments.
    if edge.lane == Lane::BikeLane {
        weight *= policy.bike_lane_weight;
    }
    if edge.lane == Lane::PedestrianOnly {
        weight *= policy.pedestrian_only_weight;
    }
    // Prefer flat: every 1% of grade adds grade_weight_per_pct.
    weight *= 1.0 + edge.grade_pct.abs() * policy.grade_weight_per_pct;
    // Prefer smooth paved (reference 1.0); rougher surfaces cost more.
    weight *= match edge.surface {
        Surface::SmoothPaved => 1.0,
        Surface::RoughPaved => policy.rough_paved_weight,
        Surface::Gravel => policy.gravel_weight,
        Surface::Dirt => policy.dirt_weight,
    };
    weight
}

/// Oracle gates: NEW deterministic pure functions built for this
/// programme. They are not pt-oracle — pt-oracle is not a working truth
/// gate (see the programme audit constraint), so every gate here is a
/// fresh pure function. Each gate takes its limit as a parameter: no
/// fixed constants live here.
pub mod oracle_gates {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum GateVerdict {
        Allow,
        Deny(&'static str),
    }

    /// Oracle gate for the TRICYCLE_MAX_KG limit: load above the limit
    /// is DENYed. The limit value arrives as a parameter — at the call
    /// site it is Policy.max_load_kg. The profile carries no weight
    /// value (B0 verified max_weight_kg null), so there is no fixed
    /// constant to read; the knob IS the value. Boundary is exact:
    /// load equal to the limit is allowed, above it is denied.
    pub fn load_gate(load_kg: u32, tricycle_max_kg: u32) -> GateVerdict {
        if load_kg > tricycle_max_kg {
            GateVerdict::Deny("OVERLOAD")
        } else {
            GateVerdict::Allow
        }
    }

    /// Oracle gate for low battery on a long trip: battery below the
    /// swap threshold AND distance above the swap distance is DENYed —
    /// the rider needs a swap or charging stop first. Either condition
    /// alone is allowed: a short trip on a low battery is fine, and a
    /// long trip on a full battery is fine. Both thresholds arrive as
    /// parameters (Policy.swap_battery_pct and Policy.swap_distance_km
    /// at the call site). Boundaries are exact: battery equal to the
    /// threshold, or distance equal to it, is allowed.
    pub fn energy_gate(
        battery_pct: u32,
        distance_km: f64,
        swap_battery_pct: u32,
        swap_distance_km: f64,
    ) -> GateVerdict {
        if battery_pct < swap_battery_pct && distance_km > swap_distance_km {
            GateVerdict::Deny("SWAP_REQUIRED")
        } else {
            GateVerdict::Allow
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Route {
    pub waypoints: Vec<(f64, f64)>,
    pub distance_km: f64,
    pub eta_min: f64,
    /// Car eta for the same distance, comparison ONLY. Never used for
    /// tricycle dispatch; the caller logs car_eta_min vs eta_min.
    /// 0.0 on a denied route, same as eta_min.
    pub car_eta_min: f64,
    pub elevation_gain_m: f64,
    pub battery_used_pct: f64,
    pub warnings: Vec<String>,
    pub is_feasible: bool,
    pub reason_code: Option<&'static str>,
}

fn denied(
    reason: &'static str,
    distance_km: f64,
    battery_used_pct: f64,
    warnings: Vec<String>,
) -> Route {
    Route {
        waypoints: vec![],
        distance_km,
        eta_min: 0.0,
        car_eta_min: 0.0,
        elevation_gain_m: 0.0,
        battery_used_pct,
        warnings,
        is_feasible: false,
        reason_code: Some(reason),
    }
}

/// Pure deterministic routing. Origin/destination are (lat, lon) degrees.
/// Distance is the equirectangular straight line (1 deg lat = 111 km,
/// 1 deg lon at 49N = 72.8 km) — honest geography for this module,
/// not a road-network route.
pub fn route_tricycle(
    origin: (f64, f64),
    destination: (f64, f64),
    load_kg: u32,
    battery_pct: u32,
    policy: &Policy,
    context: &RouteContext,
) -> Route {
    let mut warnings: Vec<String> = Vec::new();
    // Elevation data is not available to this module: gain is reported
    // as 0 and flagged, never invented.
    warnings.push("elevation data unavailable; gain reported as 0".to_string());

    if battery_pct < policy.min_battery_pct {
        return denied("LOW_BATTERY", 0.0, 0.0, warnings);
    }
    // Oracle gate (TRICYCLE_MAX_KG): load above the policy limit is DENYed.
    if let oracle_gates::GateVerdict::Deny(reason) =
        oracle_gates::load_gate(load_kg, policy.max_load_kg)
    {
        return denied(reason, 0.0, 0.0, warnings);
    }
    // Highway filter: the policy knob decides, the context reports.
    // forbid_highways true + highway on the route = DENY.
    if policy.forbid_highways && context.contains_highway {
        warnings.push("route contains highway; DENYed by policy".to_string());
        return denied("HIGHWAY_DENIED", 0.0, 0.0, warnings);
    }
    // Grade filter: a route steeper than the policy max is excluded
    // when an alternative exists; when none exists, the breach is
    // logged as a warning and the route is kept.
    if context.max_grade_pct > policy.max_grade_pct {
        if context.alternative_exists {
            warnings.push("grade exceeds policy max; alternative exists, route excluded".to_string());
            return denied("GRADE_EXCLUDED", 0.0, 0.0, warnings);
        }
        warnings.push("grade exceeds policy max; no alternative, route kept".to_string());
    }

    // Distance: equirectangular straight line (1 deg lat = 111 km,
    // 1 deg lon at 49N = 72.8 km). Replaced the Manhattan x 111 km/deg
    // approximation at task 122: Manhattan overstates east-west legs
    // by ~52%, and the simulation (GIS_SIMULATION.md) measures honest
    // geography. Straight-line legs, not road-routed distance.
    let dx_km = (origin.0 - destination.0).abs() * 111.0;
    let dy_km = (origin.1 - destination.1).abs() * 72.8;
    let distance_km = (dx_km * dx_km + dy_km * dy_km).sqrt();
    // Oracle gate (energy): low battery AND long trip is DENYed — a
    // swap or charging stop is required first.
    if let oracle_gates::GateVerdict::Deny(reason) = oracle_gates::energy_gate(
        battery_pct,
        distance_km,
        policy.swap_battery_pct,
        policy.swap_distance_km,
    ) {
        warnings.push(
            "battery below swap threshold on a long trip; swap or charging stop required"
                .to_string(),
        );
        return denied(reason, distance_km, 0.0, warnings);
    }
    let eta_min = if policy.cruise_speed_kmh > 0.0 {
        distance_km / policy.cruise_speed_kmh * 60.0
    } else {
        0.0
    };
    // Comparison ONLY: the car eta for the same distance. Never used
    // for tricycle dispatch — it exists so the caller logs car_eta
    // vs tricycle_eta. Same zero-speed guard as the tricycle eta.
    let car_eta_min = if policy.car_speed_kmh > 0.0 {
        distance_km / policy.car_speed_kmh * 60.0
    } else {
        0.0
    };
    // Flat-ground drain; the uphill rate applies only where grade is
    // known per segment, and only a route max is known here, so the
    // flat rate is used.
    let battery_used_pct = distance_km * policy.drain_per_km_flat_pct;

    if battery_used_pct > battery_pct as f64 {
        return denied("INSUFFICIENT_ENERGY", distance_km, battery_used_pct, warnings);
    }

    Route {
        waypoints: vec![origin, destination],
        distance_km,
        eta_min,
        car_eta_min,
        elevation_gain_m: 0.0,
        battery_used_pct,
        warnings,
        is_feasible: true,
        reason_code: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(highway: bool, grade: f64, alt: bool) -> RouteContext {
        RouteContext {
            contains_highway: highway,
            max_grade_pct: grade,
            alternative_exists: alt,
        }
    }

    // Test fixture only: arbitrary knob values so tests have concrete
    // inputs. Not a product preset — the product has no presets, and
    // these values are not a grouping anyone should copy.
    fn test_policy() -> Policy {
        Policy {
            min_battery_pct: 10,
            max_load_kg: 200,
            swap_battery_pct: 20,
            swap_distance_km: 5.0,
            drain_per_km_flat_pct: 1.0,
            drain_per_km_uphill_pct: 3.0,
            cruise_speed_kmh: 20.0,
            car_speed_kmh: 50.0,
            forbid_highways: true,
            max_grade_pct: 10.0,
            bike_lane_weight: 0.8,
            grade_weight_per_pct: 0.1,
            rough_paved_weight: 1.2,
            gravel_weight: 1.5,
            dirt_weight: 2.0,
            pedestrian_only_weight: 3.0,
        }
    }

    #[test]
    fn test_battery_too_low() {
        let route = route_tricycle((0.0, 0.0), (0.1, 0.1), 50, 5, &test_policy(), &ctx(false, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("LOW_BATTERY"));
    }

    #[test]
    fn test_overload() {
        let route = route_tricycle((0.0, 0.0), (0.1, 0.1), 250, 80, &test_policy(), &ctx(false, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("OVERLOAD"));
    }

    #[test]
    fn test_overweight_boundary_route_feasible() {
        // Load exactly at the limit is allowed at the route level too:
        // the gate fires on > only. Short trip, full battery, flat.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 200, 80, &test_policy(), &ctx(false, 0.0, false));
        assert!(route.is_feasible);
    }

    #[test]
    fn test_overweight_deny_gate_order() {
        // Gate order: the battery floor is checked before the load
        // gate, so a low-battery overweight route denies LOW_BATTERY.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 250, 5, &test_policy(), &ctx(false, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("LOW_BATTERY"));
    }

    #[test]
    fn test_insufficient_energy() {
        // Equirectangular dist: dx 0.16 deg lat x 111 = 17.76 km,
        // dy 0.16 deg lon x 72.8 = 11.648 km; hypot = 21.238 km.
        // Drain 1.0%/km = 21.238%. Battery 21% is above the 20%
        // swap threshold (so the swap gate does not fire) but below
        // the 21.238% drain. (Task 122: route lengthened from 0.1
        // to 0.16 deg — the old Manhattan 22.2 km became 13.27 km
        // under honest geography, which no longer isolates this gate.)
        let route = route_tricycle((0.0, 0.0), (0.16, 0.16), 100, 21, &test_policy(), &ctx(false, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("INSUFFICIENT_ENERGY"));
    }

    #[test]
    fn test_feasible_route() {
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 0.0, false));
        assert!(route.is_feasible);
        assert!(route.distance_km > 0.0);
        assert!(route.eta_min > 0.0);
        assert!(route.battery_used_pct < 80.0);
        assert_eq!(route.waypoints.len(), 2);
        assert_eq!(route.elevation_gain_m, 0.0);
        assert!(!route.warnings.is_empty());
    }

    #[test]
    fn test_route_returns_all_fields() {
        let start = (49.2827, -123.1207);
        let end = (49.2850, -123.1100);
        let res = route_tricycle(start, end, 20, 80, &test_policy(), &ctx(false, 0.0, false));
        // Equirectangular: dx 0.0023 deg lat x 111 = 0.2553 km,
        // dy 0.0107 deg lon x 72.8 = 0.77896 km; hypot = 0.819730 km.
        // (Task 122: replaced the Manhattan 1.443 km approximation.)
        assert!((res.distance_km - 0.819730).abs() < 1e-6);
        // eta: 0.819730 / 20 x 60 = 2.459 min.
        assert!((res.eta_min - 2.459189).abs() < 1e-6);
        assert_eq!(res.elevation_gain_m, 0.0);
        // battery: 0.819730 km x 1.0%/km = 0.819730%.
        assert!((res.battery_used_pct - 0.819730).abs() < 1e-6);
        assert_eq!(res.waypoints, vec![start, end]);
        assert!(!res.warnings.is_empty());
        assert!(res.is_feasible);
    }

    #[test]
    fn test_policy_knobs_change_outcome() {
        // Same trip, two policies: a strict min-battery knob DENYs a trip
        // the lenient knob allows. Policy is an input, not a fixed rule.
        let mut strict = test_policy();
        strict.min_battery_pct = 50;
        let lenient = test_policy();
        let denied = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 30, &strict, &ctx(false, 0.0, false));
        assert!(!denied.is_feasible);
        assert_eq!(denied.reason_code, Some("LOW_BATTERY"));
        let allowed = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 30, &lenient, &ctx(false, 0.0, false));
        assert!(allowed.is_feasible);
    }

    #[test]
    fn test_highway_denied_when_forbidden() {
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(true, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("HIGHWAY_DENIED"));
    }

    #[test]
    fn test_highway_allowed_when_knob_off() {
        // Same highway route, knob off: the filter does not fire.
        let mut p = test_policy();
        p.forbid_highways = false;
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &p, &ctx(true, 0.0, false));
        assert!(route.is_feasible);
    }

    #[test]
    fn test_highway_knob_on_no_highway() {
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 0.0, false));
        assert!(route.is_feasible);
    }

    #[test]
    fn test_highway_deny_long_route() {
        // Highway alone denies, even on a long trip with a full
        // battery and a legal load: 0.05 deg is about 5.55 km.
        let route = route_tricycle((0.0, 0.0), (0.05, 0.0), 50, 80, &test_policy(), &ctx(true, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("HIGHWAY_DENIED"));
    }

    #[test]
    fn test_highway_deny_gate_order() {
        // Gate order: overload is checked before the highway gate, so
        // an overloaded highway route denies OVERLOAD, not HIGHWAY_DENIED.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 250, 80, &test_policy(), &ctx(true, 0.0, false));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("OVERLOAD"));
    }

    #[test]
    fn test_grade_excluded_when_alternative() {
        // 12% grade, max 10%, alternative exists: route excluded.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 12.0, true));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("GRADE_EXCLUDED"));
    }

    #[test]
    fn test_grade_kept_and_logged_when_no_alternative() {
        // 12% grade, max 10%, no alternative: route kept, breach logged.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 12.0, false));
        assert!(route.is_feasible);
        assert!(route.warnings.iter().any(|w| w.contains("grade exceeds")));
    }

    #[test]
    fn test_grade_within_limit() {
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 8.0, true));
        assert!(route.is_feasible);
    }

    #[test]
    fn test_grade_threshold_is_a_knob() {
        // Same 12% route, threshold raised to 100: the filter does not fire.
        let mut p = test_policy();
        p.max_grade_pct = 100.0;
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &p, &ctx(false, 12.0, true));
        assert!(route.is_feasible);
    }

    #[test]
    fn test_grade_at_threshold_is_kept() {
        // Grade exactly at the 10% limit with a flat alternative: kept.
        // The gate fires on grade above the limit, not at it.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 10.0, true));
        assert!(route.is_feasible);
    }

    #[test]
    fn test_grade_exclusion_carries_alternative_warning() {
        // A steep route excluded in favour of a flat alternative must
        // say so in its telemetry, not only in its reason code.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(false, 12.0, true));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("GRADE_EXCLUDED"));
        assert!(route
            .warnings
            .iter()
            .any(|w| w.contains("alternative exists, route excluded")));
    }

    #[test]
    fn test_grade_gate_after_highway_gate() {
        // Gate order: the highway gate fires before the grade gate, so
        // a steep highway route with a flat alternative denies
        // HIGHWAY_DENIED, not GRADE_EXCLUDED.
        let route = route_tricycle((0.0, 0.0), (0.01, 0.01), 20, 80, &test_policy(), &ctx(true, 12.0, true));
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("HIGHWAY_DENIED"));
    }

    #[test]
    fn test_prefer_bike_lane() {
        let shared = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        let bike = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::BikeLane,
        };
        assert!(edge_weight(&bike, &test_policy()) < edge_weight(&shared, &test_policy()));
    }

    #[test]
    fn test_bike_lane_preferred_within_20_percent() {
        // A bike lane route 20% longer than the car-only road still
        // wins: 120m x 0.8 = 96 < 100m x 1.0 = 100. edge_weight scores
        // length, and at equal speed length is the ETA proxy, so a
        // bike lane 20% longer is a bike lane with an ETA 20% worse.
        let shared = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        let bike = Edge {
            length_m: 120.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::BikeLane,
        };
        assert!(edge_weight(&bike, &test_policy()) < edge_weight(&shared, &test_policy()));
    }

    #[test]
    fn test_bike_lane_loses_beyond_20_percent() {
        // The preference has a limit: a bike lane 30% longer loses
        // under the fixture knob — 130m x 0.8 = 104 > 100. Where the
        // crossover sits is set by the bike_lane_weight knob, not by
        // this module.
        let shared = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        let bike = Edge {
            length_m: 130.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::BikeLane,
        };
        assert!(edge_weight(&bike, &test_policy()) > edge_weight(&shared, &test_policy()));
    }

    #[test]
    fn test_prefer_flat() {
        let flat = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        let steep = Edge {
            length_m: 100.0,
            grade_pct: 5.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        assert!(edge_weight(&flat, &test_policy()) < edge_weight(&steep, &test_policy()));
    }

    #[test]
    fn test_prefer_smooth_paved() {
        let smooth = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        let rough = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::RoughPaved,
            lane: Lane::SharedRoad,
        };
        let gravel = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::Gravel,
            lane: Lane::SharedRoad,
        };
        let dirt = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::Dirt,
            lane: Lane::SharedRoad,
        };
        let p = test_policy();
        assert!(edge_weight(&smooth, &p) < edge_weight(&rough, &p));
        assert!(edge_weight(&rough, &p) < edge_weight(&gravel, &p));
        assert!(edge_weight(&gravel, &p) < edge_weight(&dirt, &p));
    }

    #[test]
    fn test_preference_knobs_change_outcome() {
        // Same two segments: with the bike lane knob at 1.0 the bike
        // lane scores equal to the shared road; at 0.5 it wins.
        let shared = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::SharedRoad,
        };
        let bike = Edge {
            length_m: 100.0,
            grade_pct: 0.0,
            surface: Surface::SmoothPaved,
            lane: Lane::BikeLane,
        };
        let mut neutral = test_policy();
        neutral.bike_lane_weight = 1.0;
        assert_eq!(
            edge_weight(&bike, &neutral),
            edge_weight(&shared, &neutral)
        );
        let mut prefer = test_policy();
        prefer.bike_lane_weight = 0.5;
        assert!(edge_weight(&bike, &prefer) < edge_weight(&shared, &prefer));
    }

    #[test]
    fn test_load_gate_denies_above_limit() {
        assert_eq!(
            oracle_gates::load_gate(250, 200),
            oracle_gates::GateVerdict::Deny("OVERLOAD")
        );
    }

    #[test]
    fn test_load_gate_boundary_is_allowed() {
        // Load equal to TRICYCLE_MAX_KG is allowed; the gate fires on >.
        assert_eq!(
            oracle_gates::load_gate(200, 200),
            oracle_gates::GateVerdict::Allow
        );
    }

    #[test]
    fn test_load_gate_allows_below_limit() {
        assert_eq!(
            oracle_gates::load_gate(199, 200),
            oracle_gates::GateVerdict::Allow
        );
    }

    #[test]
    fn test_energy_gate_denies_low_battery_long_trip() {
        assert_eq!(
            oracle_gates::energy_gate(15, 6.0, 20, 5.0),
            oracle_gates::GateVerdict::Deny("SWAP_REQUIRED")
        );
    }

    #[test]
    fn test_energy_gate_allows_low_battery_short_trip() {
        assert_eq!(
            oracle_gates::energy_gate(15, 4.0, 20, 5.0),
            oracle_gates::GateVerdict::Allow
        );
    }

    #[test]
    fn test_energy_gate_allows_full_battery_long_trip() {
        assert_eq!(
            oracle_gates::energy_gate(25, 6.0, 20, 5.0),
            oracle_gates::GateVerdict::Allow
        );
    }

    #[test]
    fn test_energy_gate_boundaries_are_allowed() {
        // Battery equal to the threshold, or distance equal to it, is
        // allowed — the gate fires on < and > only.
        assert_eq!(
            oracle_gates::energy_gate(20, 6.0, 20, 5.0),
            oracle_gates::GateVerdict::Allow
        );
        assert_eq!(
            oracle_gates::energy_gate(15, 5.0, 20, 5.0),
            oracle_gates::GateVerdict::Allow
        );
    }

    #[test]
    fn test_route_denies_low_battery_long_trip_with_swap_reason() {
        // 0.05 degrees ≈ 5.55 km; battery 15 is above the 10% floor but
        // below the 20% swap threshold, so SWAP_REQUIRED fires.
        // Signature order: (origin, destination, load_kg, battery_pct).
        let route = route_tricycle(
            (0.0, 0.0),
            (0.05, 0.0),
            50,
            15,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("SWAP_REQUIRED"));
    }

    #[test]
    fn test_swap_denial_carries_swap_warning() {
        // The swap stop is not only a reason code: the denied route
        // must carry the swap warning in its telemetry so the caller
        // sees what the rider has to do.
        let route = route_tricycle(
            (0.0, 0.0),
            (0.05, 0.0),
            50,
            15,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("SWAP_REQUIRED"));
        assert!(route
            .warnings
            .iter()
            .any(|w| w.contains("swap or charging stop required")));
    }

    #[test]
    fn test_swap_gate_after_highway_gate() {
        // Gate order: the highway gate fires before the energy gate
        // (it needs no distance), so a low-battery long highway trip
        // denies HIGHWAY_DENIED, not SWAP_REQUIRED.
        let route = route_tricycle(
            (0.0, 0.0),
            (0.05, 0.0),
            50,
            15,
            &test_policy(),
            &ctx(true, 0.0, false),
        );
        assert!(!route.is_feasible);
        assert_eq!(route.reason_code, Some("HIGHWAY_DENIED"));
    }

    #[test]
    fn test_car_eta_is_comparison_only() {
        // Equirectangular: dx 0.01 deg lat x 111 = 1.11 km,
        // dy 0.01 deg lon x 72.8 = 0.728 km; hypot = 1.3274 km.
        // Tricycle at 20 km/h is 3.982 min; car at 50 km/h is
        // 1.593 min. Both are reported on the Route so the caller
        // logs car_eta vs tricycle_eta. (Task 122: was 2.22 km /
        // 6.66 / 2.664 min under the Manhattan approximation.)
        let route = route_tricycle(
            (0.0, 0.0),
            (0.01, 0.01),
            50,
            80,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        assert!(route.is_feasible);
        assert!((route.eta_min - 3.982).abs() < 0.01);
        assert!((route.car_eta_min - 1.593).abs() < 0.01);
        assert!(route.car_eta_min < route.eta_min);
    }

    #[test]
    fn test_car_speed_knob_changes_only_car_eta() {
        let mut slow_car = test_policy();
        slow_car.car_speed_kmh = 25.0;
        let base = route_tricycle(
            (0.0, 0.0),
            (0.01, 0.01),
            50,
            80,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        let slow = route_tricycle(
            (0.0, 0.0),
            (0.01, 0.01),
            50,
            80,
            &slow_car,
            &ctx(false, 0.0, false),
        );
        // Tricycle eta is untouched; only the comparison eta moves.
        assert_eq!(base.eta_min, slow.eta_min);
        assert!(slow.car_eta_min > base.car_eta_min);
    }

    #[test]
    fn test_denied_route_has_zero_car_eta() {
        let route = route_tricycle(
            (0.0, 0.0),
            (0.1, 0.1),
            250,
            80,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        assert!(!route.is_feasible);
        assert_eq!(route.car_eta_min, 0.0);
        assert_eq!(route.eta_min, 0.0);
    }

    #[test]
    fn test_deterministic_same_inputs_same_route() {
        // Same origin/destination/load/battery = same route, same ETA.
        // route_tricycle is a pure function: no time, no randomness,
        // no I/O, so identical inputs must yield an identical Route.
        let first = route_tricycle(
            (49.28, -123.12),
            (49.30, -123.10),
            50,
            80,
            &test_policy(),
            &ctx(false, 2.0, false),
        );
        let second = route_tricycle(
            (49.28, -123.12),
            (49.30, -123.10),
            50,
            80,
            &test_policy(),
            &ctx(false, 2.0, false),
        );
        assert_eq!(first, second);
        assert_eq!(first.eta_min, second.eta_min);
        assert_eq!(first.distance_km, second.distance_km);
    }

    #[test]
    fn test_deterministic_same_inputs_same_denial() {
        // Determinism holds on the denied path too: same inputs that
        // deny must deny with the same reason code every time.
        let first = route_tricycle(
            (0.0, 0.0),
            (0.1, 0.1),
            250,
            80,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        let second = route_tricycle(
            (0.0, 0.0),
            (0.1, 0.1),
            250,
            80,
            &test_policy(),
            &ctx(false, 0.0, false),
        );
        assert_eq!(first, second);
        assert_eq!(first.reason_code, Some("OVERLOAD"));
    }
}
