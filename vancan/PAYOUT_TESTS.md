# Payout Tests & Rounding Logic

## Split Configuration
VANCAN_SPLIT = { canner: 69%, driver: 21%, vancan: 10% }

## Rounding Strategy
To avoid floating point errors and ensure the ledger always balances to the cent:
1. All shares are calculated using integer division (floor).
2. The `vancan` share is calculated as the residual: `Total - Canner - Driver`.
3. This ensures `Canner + Driver + VanCan == Total` is always true.

## Test Case: Task 043 (Single Can)
- **Input**: 10 cents (1 can)
- **Canner (69%)**: `floor(10 * 0.69)` = `floor(6.9)` = **6 cents**
- **Driver (21%)**: `floor(10 * 0.21)` = `floor(2.1)` = **2 cents**
- **VanCan (10% + residual)**: `10 - 6 - 2` = **2 cents**
- **Total**: 6 + 2 + 2 = **10 cents** (MATCH)

## Test Execution Results (Task 055)

Ran `cargo test` in `vancan/` on 2026-11-20 (all 28 tests, 0 failures):

```text
running 28 tests
test dispatch::tests::test_assign_driver_closest_only ... ok
test dispatch::tests::test_assign_driver_denies_assigned_lot ... ok
test dispatch::tests::test_assign_driver_skips_inactive_and_busy ... ok
test dispatch::tests::test_dispatch_logging_deterministic ... ok
test dispatch::tests::test_haversine_known_distance ... ok
test oracle_gates::tests::test_active_lot_gate ... ok
test payout::ledger::tests::test_append_only_ledger ... ok
test payout::tests::test_333c ... ok
test payout::tests::test_depot_not_estimate ... ok
test payout::tests::test_invalid_percentage_gate ... ok
test payout::tests::test_large_1000_cans ... ok
test payout::tests::test_mix_cans_and_glass ... ok
test payout::tests::test_negative_amount_gate ... ok
test oracle_gates::tests::test_already_assigned_gate ... ok
test oracle_gates::tests::test_eligibility_gate ... ok
test payout::tests::test_negative_total_deny ... ok
test payout::tests::test_one_can ... ok
test payout::tests::test_100x10c ... ok
test payout::tests::test_rejected_payout_on_depot_only ... ok
test payout::tests::test_valid_payout ... ok
test payout::tests::test_zero_amount ... ok
test payout::tests::test_zero_cans ... ok
test state::tests::test_full_run ... ok
test state::tests::test_illegal_transitions ... ok
test state::tests::test_legal_transitions ... ok
test payout::tests::test_real_payouts_disabled ... ok
test payout::tests::test_rejected_over_20pct_review ... ok
test payout::tests::test_rejected_exceeds_estimated_deny ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

   Doc-tests vancan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
