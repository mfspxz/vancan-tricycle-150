# VanCan Simulation

VanCan is a system for managing the collection of beverage containers. 
**Current Status: SIMULATION ONLY.** 
No real-world pickups, depot trips, or financial transactions are permitted. All actions are simulated (`is_simulated=true`).

## How to run VanCan locally in 3 commands

```sh
cd vancan
cargo test
python3 -m http.server 8000
```

Then open http://localhost:8000/canner/post_lot.html (canner), http://localhost:8000/driver/index.html (driver), or http://localhost:8000/admin/index.html (admin) in a browser. `cargo test` runs the dispatch, state machine, and oracle-gate unit tests. Everything is SIMULATED — no real pickups, no real money.

## How to do a SIMULATED Dogfood Run

A "dogfood run" is a complete end-to-end walk-through of the system using simulated data to verify the state machine and payout logic.

### 1. Setup
- Ensure the environment is set to `REAL_PAYOUTS=false`.
- Use the simulation UI pages located in `vancan/canner/`, `vancan/driver/`, and `vancan/admin/`.

### 2. The Simulation Workflow
1. **Canner Request**: A simulated canner creates a pickup request.
2. **Dispatch**: An admin assigns the request to a driver.
3. **Pickup**: The driver marks the lot as "Picked Up" (SIMULATED).
4. **Depot Trip**: The driver marks the lot as "Dropped at Depot" (SIMULATED).
5. **Payout**: The system calculates the split based on the redeemed deposit.

### 3. Payout Verification
All payouts must follow the `VANCAN_SPLIT` configuration:
- **Canner**: 69%
- **Driver**: 21%
- **VanCan**: 10%

Money is handled in integer cents only. No floats.
Example: For a 1000c redemption:
- Canner: 690c
- Driver: 210c
- VanCan: 100c

### 4. Logging the Run
Every dogfood run must be documented in the `DOGFOOD_LOG.md` file. 

**Log Format:**
```text
## Run [Date] - [Run ID]
- **Scenario**: [e.g., Single lot pickup, multi-lot route]
- **Canner ID**: [ID]
- **Driver ID**: [ID]
- **Lot ID**: [ID]
- **Redeemed Amount**: [Cents]
- **Payouts**:
    - Canner: [Cents] (Expected: 69%)
    - Driver: [Cents] (Expected: 21%)
    - VanCan: [Cents] (Expected: 10%)
- **Result**: [PASS/FAIL]
- **Notes**: [Any discrepancies or UI bugs]
```

## Project Layout
- `vancan/dispatch/`: State machine and routing logic.
- `vancan/payout/`: Payout calculation logic.
- `vancan/dispatch/oracle_gates.rs`: Deterministic pure functions for validation.
- `vancan/canner/`, `vancan/driver/`, `vancan/admin/`: Static HTML/JS UI.
