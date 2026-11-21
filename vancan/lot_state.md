# VanCan Lot State Machine

This document defines the deterministic state transitions for a VanCan lot. 
As per Task 032, the state machine is linear. No other transitions are permitted.

## State Sequence

1. **LOT_POSTED**
   - Initial state. The canner has requested a pickup.
   - Transition to `DRIVER_ASSIGNED` when a driver accepts the lot.

2. **DRIVER_ASSIGNED**
   - A driver is committed to the pickup.
   - Transition to `PICKED_UP` when the driver confirms the physical collection of the bags.

3. **PICKED_UP**
   - Bags are in the driver's possession.
   - Transition to `DEPOT_RECEIPT_ENTERED` when the driver enters the official deposit return value from the depot.

4. **DEPOT_RECEIPT_ENTERED**
   - Total redeemed value is recorded in cents.
   - Transition to `PAYOUT_SPLIT` when the deterministic `split_payout` function calculates the distribution.

5. **PAYOUT_SPLIT**
   - Cents are allocated according to VANCAN_SPLIT (Canner: 69%, Driver: 21%, VanCan: 10%).
   - Transition to `PAYOUT_PAID` when the ledger records the transfer of simulated funds.

6. **PAYOUT_PAID**
   - Terminal state. The transaction is complete.

## Transition Map

| Current State | Next State | Trigger |
| :--- | :--- | :--- |
| `LOT_POSTED` | `DRIVER_ASSIGNED` | Driver Acceptance |
| `DRIVER_ASSIGNED` | `PICKED_UP` | Pickup Confirmation |
| `PICKED_UP` | `DEPOT_RECEIPT_ENTERED` | Receipt Entry |
| `DEPOT_RECEIPT_ENTERED` | `PAYOUT_SPLIT` | Payout Calculation |
| `PAYOUT_SPLIT` | `PAYOUT_PAID` | Ledger Transfer |

## Constraints
- No skipping states.
- No returning to previous states.
- No external transitions.
