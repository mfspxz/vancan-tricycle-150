//! Dispatch: pure `assign_driver` — closest available driver only.
//! Haversine distance, no DB, no time, no randomness. Every decision is
//! logged with deterministic input/output hashes (FNV-1a, no deps).
//! Money math is NOT here — it lives in payout::split_payout (A2).

use crate::oracle_gates::{gate_driver_active_lot, gate_lot_already_assigned, GateResult};
use crate::state::LotState;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Lot {
    pub id: u32,
    pub loc: LatLng,
}

#[derive(Debug, Clone, Copy)]
pub struct Driver {
    pub id: u32,
    pub loc: LatLng,
    pub is_active: bool,
}

/// Haversine distance in kilometres between two points.
/// f64 is used for DISTANCE only — money math stays integer cents.
pub fn haversine(a: LatLng, b: LatLng) -> f64 {
    const R_KM: f64 = 6371.0;
    let dlat = (b.lat - a.lat).to_radians();
    let dlng = (b.lng - a.lng).to_radians();
    let h = (dlat / 2.0).sin().powi(2)
        + a.lat.to_radians().cos()
            * b.lat.to_radians().cos()
            * (dlng / 2.0).sin().powi(2);
    2.0 * R_KM * h.sqrt().asin()
}

/// Pure: the closest available driver for a lot, or None.
/// Skips inactive drivers and drivers with an active lot (gate 201).
/// Returns None when the lot is already assigned (gate 202).
/// Ties break by lowest driver id (deterministic: min_by over id order).
pub fn assign_driver(
    lot: &Lot,
    drivers: &[Driver],
    drivers_with_active_lots: &[u32],
    assigned_lot_ids: &[u32],
) -> Option<u32> {
    if gate_lot_already_assigned(lot.id, assigned_lot_ids) != GateResult::Allow {
        return None;
    }
    drivers
        .iter()
        .filter(|d| d.is_active)
        .filter(|d| {
            gate_driver_active_lot(d.id, drivers_with_active_lots) == GateResult::Allow
        })
        .min_by(|a, b| {
            haversine(lot.loc, a.loc)
                .partial_cmp(&haversine(lot.loc, b.loc))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.id.cmp(&b.id))
        })
        .map(|d| d.id)
}

/// FNV-1a 64-bit hash — deterministic, dependency-free.
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[derive(Debug, Clone, PartialEq)]
pub struct DispatchEvent {
    pub input_hash: u64,
    pub output_hash: u64,
    pub driver_id: u32,
    pub lot_id: u32,
}

pub struct DispatchManager {
    pub events: Vec<DispatchEvent>,
}

impl DispatchManager {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Log one dispatch decision: hashes of (driver, lot, current state)
    /// and (driver, lot, next state). Same inputs => same hashes, always.
    pub fn log_decision(
        &mut self,
        driver_id: u32,
        lot_id: u32,
        current_state: LotState,
        next_state: LotState,
    ) {
        let mut input = Vec::with_capacity(24);
        input.extend_from_slice(&driver_id.to_le_bytes());
        input.extend_from_slice(&lot_id.to_le_bytes());
        input.extend_from_slice(&(current_state as u64).to_le_bytes());
        let mut output = Vec::with_capacity(24);
        output.extend_from_slice(&driver_id.to_le_bytes());
        output.extend_from_slice(&lot_id.to_le_bytes());
        output.extend_from_slice(&(next_state as u64).to_le_bytes());
        self.events.push(DispatchEvent {
            input_hash: fnv1a_64(&input),
            output_hash: fnv1a_64(&output),
            driver_id,
            lot_id,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vancouver downtown, Burnaby, Richmond (approx).
    const DOWNTOWN: LatLng = LatLng { lat: 49.2827, lng: -123.1207 };
    const BURNABY: LatLng = LatLng { lat: 49.2488, lng: -122.9805 };
    const RICHMOND: LatLng = LatLng { lat: 49.1666, lng: -123.1336 };

    #[test]
    fn test_haversine_known_distance() {
        // Downtown -> Burnaby is ~10.5 km by road, ~10.2 km straight.
        let d = haversine(DOWNTOWN, BURNABY);
        assert!(d > 9.0 && d < 12.0, "got {} km", d);
        // Same point = 0.
        assert_eq!(haversine(DOWNTOWN, DOWNTOWN), 0.0);
        // Symmetric.
        assert_eq!(haversine(DOWNTOWN, BURNABY), haversine(BURNABY, DOWNTOWN));
    }

    #[test]
    fn test_assign_driver_closest_only() {
        let lot = Lot { id: 1, loc: DOWNTOWN };
        let drivers = vec![
            Driver { id: 10, loc: RICHMOND, is_active: true },
            Driver { id: 20, loc: BURNABY, is_active: true },
        ];
        // Burnaby (~10 km) beats Richmond (~13 km).
        assert_eq!(assign_driver(&lot, &drivers, &[], &[]), Some(20));
    }

    #[test]
    fn test_assign_driver_skips_inactive_and_busy() {
        let lot = Lot { id: 1, loc: DOWNTOWN };
        let drivers = vec![
            Driver { id: 20, loc: BURNABY, is_active: false },
            Driver { id: 30, loc: BURNABY, is_active: true },
            Driver { id: 40, loc: RICHMOND, is_active: true },
        ];
        // 20 inactive, 30 has an active lot -> 40 wins despite distance.
        assert_eq!(assign_driver(&lot, &drivers, &[30], &[]), Some(40));
        // Nobody available -> None.
        assert_eq!(assign_driver(&lot, &drivers, &[30, 40], &[]), None);
    }

    #[test]
    fn test_assign_driver_denies_assigned_lot() {
        let lot = Lot { id: 1, loc: DOWNTOWN };
        let drivers = vec![Driver { id: 20, loc: BURNABY, is_active: true }];
        assert_eq!(assign_driver(&lot, &drivers, &[], &[1]), None);
    }

    #[test]
    fn test_dispatch_logging_deterministic() {
        let mut m1 = DispatchManager::new();
        let mut m2 = DispatchManager::new();
        m1.log_decision(101, 202, LotState::LotPosted, LotState::DriverAssigned);
        m2.log_decision(101, 202, LotState::LotPosted, LotState::DriverAssigned);
        assert_eq!(m1.events, m2.events);
        assert_eq!(m1.events.len(), 1);
        assert_eq!(m1.events[0].driver_id, 101);
        assert_eq!(m1.events[0].lot_id, 202);
        // Input and output hashes differ (different state discriminants).
        assert_ne!(m1.events[0].input_hash, m1.events[0].output_hash);
    }
}
