// New deterministic pure functions — NOT the pt-oracle crate.
// (2026-11-20 audit: the crate is unbuildable, gate.rs orphaned, default
// gate proves any non-empty claim, 0 test-run evidence.) Every gate here
// is written in this file with explicit rules and a reason code on DENY.

#[derive(Debug, PartialEq)]
pub enum GateResult {
    Allow,
    Deny(u16, &'static str), // (reason code, reason)
}

/// Task 030 gate: a driver who already has an active lot cannot take
/// another. `drivers_with_active_lots` is the caller-supplied list of
/// driver ids currently holding a lot (no DB inside the gate).
pub fn gate_driver_active_lot(
    driver_id: u32,
    drivers_with_active_lots: &[u32],
) -> GateResult {
    if drivers_with_active_lots.contains(&driver_id) {
        GateResult::Deny(201, "driver already has an active lot")
    } else {
        GateResult::Allow
    }
}

/// A lot that is already assigned cannot be assigned again.
pub fn gate_lot_already_assigned(lot_id: u32, assigned_lot_ids: &[u32]) -> GateResult {
    if assigned_lot_ids.contains(&lot_id) {
        GateResult::Deny(202, "lot already assigned")
    } else {
        GateResult::Allow
    }
}

/// Basic eligibility: the driver must be active and have a valid id.
pub fn gate_driver_eligibility(driver_id: u32, is_active: bool) -> GateResult {
    if !is_active {
        return GateResult::Deny(101, "driver inactive");
    }
    if driver_id == 0 {
        return GateResult::Deny(102, "invalid driver id");
    }
    GateResult::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_active_lot_gate() {
        assert_eq!(
            gate_driver_active_lot(7, &[3, 7, 9]),
            GateResult::Deny(201, "driver already has an active lot")
        );
        assert_eq!(
            gate_driver_active_lot(5, &[3, 7, 9]),
            GateResult::Allow
        );
        assert_eq!(gate_driver_active_lot(7, &[]), GateResult::Allow);
    }

    #[test]
    fn test_already_assigned_gate() {
        assert_eq!(
            gate_lot_already_assigned(42, &[41, 42]),
            GateResult::Deny(202, "lot already assigned")
        );
        assert_eq!(gate_lot_already_assigned(43, &[41, 42]), GateResult::Allow);
    }

    #[test]
    fn test_eligibility_gate() {
        assert_eq!(
            gate_driver_eligibility(1, true),
            GateResult::Allow
        );
        assert_eq!(
            gate_driver_eligibility(1, false),
            GateResult::Deny(101, "driver inactive")
        );
        assert_eq!(
            gate_driver_eligibility(0, true),
            GateResult::Deny(102, "invalid driver id")
        );
    }
}
