# VanCan Matching Rules

This document defines the deterministic logic for matching a pickup lot to a driver. Matching is a pure function; it does not use AI, heuristics, or random selection.

## V1 Strict Constraints
- **No ML:** No Machine Learning. No predictive models or "smart" matching.
- **No Surge Pricing:** No dynamic pricing or incentive-based matching.
- **No Batching:** In v1, one lot is matched to one driver. No grouping of multiple lots into a single route.
- **Dumb + Strict:** Logic must be deterministic and transparent.

## Matching Priority (The Order of Precedence)

When multiple drivers are available for a pending lot, the system selects the driver based on the following criteria, evaluated in strict order:

1. **Proximity (Closest Available Driver)**
   - The driver with the shortest travel distance to the lot location is selected first.
   - Distance is calculated using a deterministic routing function.

2. **Timing (Earliest Pickup Window)**
   - If multiple drivers are equidistant (or within the same distance bucket), the driver whose availability window starts earliest is selected.

3. **Capacity (Biggest Lot that Fits Vehicle)**
   - If proximity and timing are tied, the system prioritizes the "biggest lot" (highest volume/weight) that fits within the driver's remaining vehicle capacity. This maximizes efficiency per trip.

## Constraints

- **Vehicle Fit:** A lot can only be matched to a driver if the lot's total volume/weight is $\le$ the driver's current available vehicle capacity.
- **Simulation Mode:** All matching currently occurs in simulation. Matches are labeled `SIMULATED`.
- **Deterministic Gate:** The matching process must be a pure function. Given the same set of available drivers and lots, the output must always be identical.

## Summary Table

| Priority | Criterion | Logic | Goal |
| :--- | :--- | :--- | :--- |
| 1 | Proximity | Min(Distance) | Reduce fuel/time |
| 2 | Timing | Min(Window Start) | Faster service |
| 3 | Capacity | Max(Lot Size $\le$ Capacity) | Maximize load |
