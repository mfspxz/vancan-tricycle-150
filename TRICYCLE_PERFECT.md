# TRICYCLE PERFECT

This document defines the deterministic performance targets for the Tricycle GIS routing and simulation engine.

## Routing Constraints (Hard Gates)
The following conditions must be strictly avoided in all generated routes:
- **Battery 0%**: 0 occurrences. The system must never route a vehicle to a state of total power depletion.
- **Highway Usage**: 0 occurrences. Tricycles are prohibited from highway segments.
- **Steep Grade**: 0 occurrences of Grade > 10% unless specifically logged as a required path in the GIS dataset.
- **Overload**: 0 occurrences. Routes must never exceed the maximum rated payload of the vehicle.

## Accuracy Targets
- **ETA Precision**: 90%+ of all simulated arrivals must fall within a 20% window of the predicted ETA.

## Validation
These metrics are verified against the GIS simulation logs. Any deviation from these zeros or the ETA percentage constitutes a regression in the routing logic.
