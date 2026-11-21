/// Payout logic for VanCan.
/// Config VANCAN_SPLIT = { canner: 69, driver: 21, vancan: 10 }
/// All money handled in integer cents. No floats.
///
/// Task 054: feature flag. REAL_PAYOUTS=false today — ledger /
/// fake money only. No real e-transfer today. The flag exists so
/// a future real-payment integration has ONE gate to check; while
/// it is false, no code path may initiate a real transfer.
/// Flipping it is a deliberate, authorized decision — the test
/// test_real_payouts_disabled fails on any flip, so it cannot
/// happen silently.
pub const REAL_PAYOUTS: bool = false;
///
/// Payout ledger (task 052): append-only. No updates or deletes.
/// A correction is a new entry with a reason — see ledger.rs.
/// The ledger is the record of what was paid; split_payout is
/// the computation of what should be paid. Neither rewrites the
/// other.
pub mod ledger;

#[derive(Debug, PartialEq, Eq)]
pub struct Payout {
    pub canner_cents: i64,
    pub driver_cents: i64,
    pub vancan_cents: i64,
    pub total_redeemed: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PayoutError {
    InvalidCannerPercentage,
    NegativeAmount,
    SumMismatch,
    /// Task 049: rejected > estimated. The lot is flagged for
    /// review — no payout is computed, nothing auto-pays.
    RejectedExceedsEstimated,
}

/// Task 049: derive the depot count from estimated + rejected.
/// Returns Ok(estimated - rejected) when the counts are sane.
/// DENYs with RejectedExceedsEstimated when rejected > estimated —
/// more rejects than the estimate claims is impossible, so the lot
/// is flagged for review and no payout is computed. Callers must
/// run this BEFORE split_payout and only split on Ok.
/// Boundary: rejected == estimated is valid (depot 0, pays 0,0,0).
///
/// Task 053: payout runs on the DEPOT count, never the estimate.
/// The estimate is display only — it enters depot_count (to
/// derive the depot count) and never reaches split_payout.
/// Two lots with the same depot count pay identically no matter
/// how different their estimates are (see test_depot_not_estimate).
pub fn depot_count(estimated: i64, rejected: i64) -> Result<i64, PayoutError> {
    if rejected > estimated {
        return Err(PayoutError::RejectedExceedsEstimated);
    }
    Ok(estimated - rejected)
}

/// split_payout calculates the distribution of redeemed deposits.
/// This function implements the deterministic payout rules.
///
/// Rule: Canner always receives exactly 69% of total redeemed.
/// Rule: Any negative payout result is a DENY.
/// Rule: Canner percent != 69 is a DENY (Oracle Gate).
///
/// Rounding (task 043): all shares use integer floor division —
/// canner = floor(total * 69 / 100), driver = floor(total * 21 / 100).
/// VanCan is NOT floor(total * 10 / 100): it takes the remainder,
/// total - canner - driver, so the fractional cents lost to flooring
/// (0.9 + 0.1 on a 10c split) land in VanCan's share and the sum
/// always equals the total exactly. No floats anywhere.
pub fn split_payout(total_redeemed: i64, canner_pct: u8) -> Result<Payout, PayoutError> {
    // Oracle Gate: canner percent != 69 = DENY
    // This is a new pure function implementation, NOT the pt-oracle crate.
    if canner_pct != 69 {
        return Err(PayoutError::InvalidCannerPercentage);
    }

    if total_redeemed < 0 {
        return Err(PayoutError::NegativeAmount);
    }

    // Integer math for split: 69%, 21%, 10%
    // We calculate the canner share first, then driver, then vancan gets the remainder
    // to ensure the total always sums to total_redeemed exactly.
    
    let canner_cents = (total_redeemed * 69) / 100;
    let driver_cents = (total_redeemed * 21) / 100;
    let vancan_cents = total_redeemed - canner_cents - driver_cents;

    // Oracle Gate: Any payout negative = DENY
    if canner_cents < 0 || driver_cents < 0 || vancan_cents < 0 {
        return Err(PayoutError::NegativeAmount);
    }

    // Final audit: sum must equal total
    if canner_cents + driver_cents + vancan_cents != total_redeemed {
        return Err(PayoutError::SumMismatch);
    }

    Ok(Payout {
        canner_cents,
        driver_cents,
        vancan_cents,
        total_redeemed,
    })
}

/// Task 050: payout status. A lot is either payable or held
/// for REVIEW. REVIEW means the payout is computed but MUST NOT
/// auto-pay — a human looks at it first.
#[derive(Debug, PartialEq, Eq)]
pub enum PayoutStatus {
    /// Rejects within bounds: the payout may proceed.
    Pay,
    /// Rejects over 20% of the estimate: hold for REVIEW.
    /// Do NOT auto-pay.
    Review,
}

/// Task 050: rejected > 20% of estimated -> REVIEW, do NOT auto-pay.
/// Integer cross-multiplication, no floats, no division:
/// Review iff rejected * 100 > estimated * 20. Exactly 20% is Pay
/// (the rule is strictly greater than). Reuses the 049 gate:
/// rejected > estimated is still an Err, not a status.
pub fn payout_status(estimated: i64, rejected: i64) -> Result<PayoutStatus, PayoutError> {
    // 049 gate first: impossible counts DENY outright.
    depot_count(estimated, rejected)?;
    if rejected * 100 > estimated * 20 {
        Ok(PayoutStatus::Review)
    } else {
        Ok(PayoutStatus::Pay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_payout() {
        // 480c * 0.69 = 331.2 -> 331c
        // 480c * 0.21 = 100.8 -> 100c
        // 480 - 331 - 100 = 49c
        let res = split_payout(480, 69).unwrap();
        assert_eq!(res.canner_cents, 331);
        assert_eq!(res.driver_cents, 100);
        assert_eq!(res.vancan_cents, 49);
        assert_eq!(res.total_redeemed, 480);
    }

    #[test]
    fn test_100x10c() {
        // Task 041: 100 x 10c = 1000c -> canner 690, driver 210, vancan 100
        let total = 100 * 10;
        let res = split_payout(total, 69).unwrap();
        assert_eq!(res.canner_cents, 690);
        assert_eq!(res.driver_cents, 210);
        assert_eq!(res.vancan_cents, 100);
        assert_eq!(res.total_redeemed, 1000);
    }

    #[test]
    fn test_invalid_percentage_gate() {
        // Canner percent != 69 must DENY
        let res = split_payout(1000, 70);
        assert_eq!(res, Err(PayoutError::InvalidCannerPercentage));
        
        let res2 = split_payout(1000, 68);
        assert_eq!(res2, Err(PayoutError::InvalidCannerPercentage));
    }

    #[test]
    fn test_negative_amount_gate() {
        // Negative total must DENY
        let res = split_payout(-100, 69);
        assert_eq!(res, Err(PayoutError::NegativeAmount));
    }

    #[test]
    fn test_zero_cans() {
        // Task 042: 0 cans -> 0,0,0. No crash.
        let total = 0 * 10;
        let res = split_payout(total, 69).unwrap();
        assert_eq!(res.canner_cents, 0);
        assert_eq!(res.driver_cents, 0);
        assert_eq!(res.vancan_cents, 0);
        assert_eq!(res.total_redeemed, 0);
    }

    #[test]
    fn test_one_can() {
        // Task 043: 1 can = 10c -> canner 6, driver 2, vancan 2.
        // Rounding: floor(10 * 69 / 100) = floor(6.9) = 6;
        // floor(10 * 21 / 100) = floor(2.1) = 2;
        // vancan = 10 - 6 - 2 = 2 (the 0.9 + 0.1 remainders).
        let total = 1 * 10;
        let res = split_payout(total, 69).unwrap();
        assert_eq!(res.canner_cents, 6);
        assert_eq!(res.driver_cents, 2);
        assert_eq!(res.vancan_cents, 2);
        assert_eq!(res.total_redeemed, 10);
    }

    #[test]
    fn test_333c() {
        // Task 044: 333c -> canner 229, driver 69, vancan 35. Sum = 333.
        // floor(333 * 69 / 100) = floor(229.77) = 229;
        // floor(333 * 21 / 100) = floor(69.93) = 69;
        // vancan = 333 - 229 - 69 = 35.
        let res = split_payout(333, 69).unwrap();
        assert_eq!(res.canner_cents, 229);
        assert_eq!(res.driver_cents, 69);
        assert_eq!(res.vancan_cents, 35);
        assert_eq!(res.canner_cents + res.driver_cents + res.vancan_cents, 333);
        assert_eq!(res.total_redeemed, 333);
    }

    #[test]
    fn test_rejected_payout_on_depot_only() {
        // Task 045: estimated 100, depot 80, rejected 20 ->
        // payout on 80 only. The rejected 20 are never paid.
        let estimated: i64 = 100;
        let rejected: i64 = 20;
        let depot = estimated - rejected; // 80
        let res = split_payout(depot, 69).unwrap();
        // floor(80 * 69 / 100) = 55; floor(80 * 21 / 100) = 16;
        // vancan = 80 - 55 - 16 = 9.
        assert_eq!(res.canner_cents, 55);
        assert_eq!(res.driver_cents, 16);
        assert_eq!(res.vancan_cents, 9);
        assert_eq!(res.total_redeemed, 80);
        // And NOT on the estimate: split of 100 would be 69/21/10.
        assert_ne!(res.canner_cents, 69);
    }

    #[test]
    fn test_mix_cans_and_glass() {
        // Task 046: Mix: 50 cans (500c) + 10 glass 10c (100c) = 600c
        // -> canner 414, driver 126, vancan 60.
        let cans: i64 = 50 * 10; // 500c
        let glass: i64 = 10 * 10; // 100c
        let total = cans + glass; // 600c
        let res = split_payout(total, 69).unwrap();
        assert_eq!(res.canner_cents, 414);
        assert_eq!(res.driver_cents, 126);
        assert_eq!(res.vancan_cents, 60);
        assert_eq!(res.total_redeemed, 600);
    }

    #[test]
    fn test_large_1000_cans() {
        // Task 047: Large: 1000 cans = 10000c
        // -> canner 6900, driver 2100, vancan 1000.
        let total = 1000 * 10; // 10000c
        let res = split_payout(total, 69).unwrap();
        assert_eq!(res.canner_cents, 6900);
        assert_eq!(res.driver_cents, 2100);
        assert_eq!(res.vancan_cents, 1000);
        assert_eq!(res.total_redeemed, 10000);
    }

    #[test]
    fn test_negative_total_deny() {
        // Task 048: Negative total -> DENY, no payout created.
        // The Result is Err, so no Payout value exists at all.
        let res = split_payout(-1, 69);
        assert!(res.is_err());
        assert_eq!(res, Err(PayoutError::NegativeAmount));
        let res2 = split_payout(-500, 69);
        assert!(res2.is_err());
        assert_eq!(res2, Err(PayoutError::NegativeAmount));
    }

    #[test]
    fn test_rejected_exceeds_estimated_deny() {
        // Task 049: rejected > estimated -> DENY, flag for review.
        let res = depot_count(100, 120);
        assert_eq!(res, Err(PayoutError::RejectedExceedsEstimated));
        // Sane counts still pass: estimated 100, rejected 20 -> depot 80.
        assert_eq!(depot_count(100, 20), Ok(80));
        // Boundary: rejected == estimated -> depot 0 (valid, pays 0,0,0).
        assert_eq!(depot_count(100, 100), Ok(0));
        // And the depot-0 split pays nothing.
        let zero = split_payout(depot_count(100, 100).unwrap(), 69).unwrap();
        assert_eq!(zero.canner_cents, 0);
        assert_eq!(zero.driver_cents, 0);
        assert_eq!(zero.vancan_cents, 0);
    }

    #[test]
    fn test_rejected_over_20pct_review() {
        // Task 050: rejected > 20% -> status REVIEW, do NOT auto-pay.
        // 30 of 100 = 30% -> Review.
        assert_eq!(payout_status(100, 30), Ok(PayoutStatus::Review));
        // 21 of 100 = 21% -> Review (just over the line).
        assert_eq!(payout_status(100, 21), Ok(PayoutStatus::Review));
        // Exactly 20% -> Pay (the rule is strictly greater than).
        assert_eq!(payout_status(100, 20), Ok(PayoutStatus::Pay));
        // No rejects -> Pay.
        assert_eq!(payout_status(100, 0), Ok(PayoutStatus::Pay));
        // Rejected > estimated is still the 049 DENY, not a status.
        assert_eq!(
            payout_status(100, 120),
            Err(PayoutError::RejectedExceedsEstimated)
        );
    }

    #[test]
    fn test_depot_not_estimate() {
        // Task 053: payout on DEPOT count, not estimated.
        // Estimated = display only. Same depot count, wildly
        // different estimates -> identical payouts.
        let depot_a = depot_count(100, 20).unwrap(); // 80
        let depot_b = depot_count(1000, 920).unwrap(); // 80
        assert_eq!(depot_a, depot_b);
        let pay_a = split_payout(depot_a, 69).unwrap();
        let pay_b = split_payout(depot_b, 69).unwrap();
        assert_eq!(pay_a, pay_b);
        assert_eq!(pay_a.canner_cents, 55);
        assert_eq!(pay_a.driver_cents, 16);
        assert_eq!(pay_a.vancan_cents, 9);
        // The estimate never reaches split_payout: there is no
        // parameter for it. The only input is the depot count.
    }

    #[test]
    fn test_real_payouts_disabled() {
        // Task 054: REAL_PAYOUTS=false today. Ledger / fake money
        // only. No real e-transfer today. This test fails on any
        // flip, so enabling real payouts is always deliberate.
        assert!(!REAL_PAYOUTS);
    }

    #[test]
    fn test_zero_amount() {
        let res = split_payout(0, 69).unwrap();
        assert_eq!(res.canner_cents, 0);
        assert_eq!(res.driver_cents, 0);
        assert_eq!(res.vancan_cents, 0);
    }
}
