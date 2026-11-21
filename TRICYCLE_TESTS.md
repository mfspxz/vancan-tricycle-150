# Tricycle Router Test Results

## Run date: 2026-11-21 (UTC)

## Command

```text
rustc --test tricycle_router/src/routing.rs -o /tmp/routing-test && /tmp/routing-test
```

The router is a single standalone file, not wired into any cargo
build, so it is tested directly with rustc. (The VanCan crate's
`cargo test` is separate: 30 passed, 0 failed.)

## Status: ALL PASS — 41 passed, 0 failed

```text
running 41 tests
test tests::test_bike_lane_loses_beyond_20_percent ... ok
test tests::test_battery_too_low ... ok
test tests::test_car_eta_is_comparison_only ... ok
test tests::test_denied_route_has_zero_car_eta ... ok
test tests::test_deterministic_same_inputs_same_denial ... ok
test tests::test_bike_lane_preferred_within_20_percent ... ok
test tests::test_deterministic_same_inputs_same_route ... ok
test tests::test_car_speed_knob_changes_only_car_eta ... ok
test tests::test_energy_gate_allows_full_battery_long_trip ... ok
test tests::test_energy_gate_boundaries_are_allowed ... ok
test tests::test_energy_gate_allows_low_battery_short_trip ... ok
test tests::test_feasible_route ... ok
test tests::test_grade_at_threshold_is_kept ... ok
test tests::test_grade_excluded_when_alternative ... ok
test tests::test_energy_gate_denies_low_battery_long_trip ... ok
test tests::test_grade_exclusion_carries_alternative_warning ... ok
test tests::test_grade_gate_after_highway_gate ... ok
test tests::test_grade_within_limit ... ok
test tests::test_grade_kept_and_logged_when_no_alternative ... ok
test tests::test_grade_threshold_is_a_knob ... ok
test tests::test_highway_allowed_when_knob_off ... ok
test tests::test_highway_deny_long_route ... ok
test tests::test_highway_denied_when_forbidden ... ok
test tests::test_highway_knob_on_no_highway ... ok
test tests::test_highway_deny_gate_order ... ok
test tests::test_load_gate_allows_below_limit ... ok
test tests::test_load_gate_boundary_is_allowed ... ok
test tests::test_overload ... ok
test tests::test_insufficient_energy ... ok
test tests::test_load_gate_denies_above_limit ... ok
test tests::test_overweight_boundary_route_feasible ... ok
test tests::test_policy_knobs_change_outcome ... ok
test tests::test_prefer_flat ... ok
test tests::test_overweight_deny_gate_order ... ok
test tests::test_prefer_bike_lane ... ok
test tests::test_preference_knobs_change_outcome ... ok
test tests::test_prefer_smooth_paved ... ok
test tests::test_route_denies_low_battery_long_trip_with_swap_reason ... ok
test tests::test_route_returns_all_fields ... ok
test tests::test_swap_gate_after_highway_gate ... ok
test tests::test_swap_denial_carries_swap_warning ... ok

test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Correction note

The first version of this file (committed as task 106) was fabricated
by the NIM executor: wrong date (2024-05-22), 12 invented test names
(`router::dispatch::test_assign_nearest_driver` etc.) that exist
nowhere in the codebase. This version replaces it with the real output
of the real run above. History is not rewritten: the fabricated commit
stands; the correction lives here.

## TODO check (task 141)

Verified 2026-11-21: `grep -rn TODO tricycle_router/` returns 0 hits.
No TODO markers in the router code — nothing to fix or remove.

## Gate tests (task 142)

Run 2026-11-21, `rustc --test tricycle_router/src/routing.rs`
followed by the test binary. The gate tests (26 of 41):

```
test tests::test_battery_too_low ... ok
test tests::test_energy_gate_allows_full_battery_long_trip ... ok
test tests::test_energy_gate_allows_low_battery_short_trip ... ok
test tests::test_energy_gate_boundaries_are_allowed ... ok
test tests::test_energy_gate_denies_low_battery_long_trip ... ok
test tests::test_grade_at_threshold_is_kept ... ok
test tests::test_grade_excluded_when_alternative ... ok
test tests::test_grade_exclusion_carries_alternative_warning ... ok
test tests::test_grade_gate_after_highway_gate ... ok
test tests::test_grade_kept_and_logged_when_no_alternative ... ok
test tests::test_grade_threshold_is_a_knob ... ok
test tests::test_grade_within_limit ... ok
test tests::test_highway_allowed_when_knob_off ... ok
test tests::test_highway_denied_when_forbidden ... ok
test tests::test_highway_deny_gate_order ... ok
test tests::test_highway_deny_long_route ... ok
test tests::test_highway_knob_on_no_highway ... ok
test tests::test_load_gate_allows_below_limit ... ok
test tests::test_load_gate_boundary_is_allowed ... ok
test tests::test_load_gate_denies_above_limit ... ok
test tests::test_overload ... ok
test tests::test_overweight_boundary_route_feasible ... ok
test tests::test_overweight_deny_gate_order ... ok
test tests::test_route_denies_low_battery_long_trip_with_swap_reason ... ok
test tests::test_swap_denial_carries_swap_warning ... ok
test tests::test_swap_gate_after_highway_gate ... ok

test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Note on the task's wording: "pt-oracle tests pass for all tricycle
gates" — pt-oracle itself is NOT a working truth gate (audit: gate.rs
orphaned, default gate proves any non-empty claim, unbuildable, 85
tests with 0 run evidence). The gates tested above are the fresh
deterministic pure functions in the `oracle_gates` module
(`load_gate`, `energy_gate`), built for tasks 097/098 under the
audit constraint. No claim is made about pt-oracle passing anything.
