/// VanCan lot state machine — deterministic, pure.
/// States (spec: lot_state.md, schema.sql events):
/// LOT_POSTED -> DRIVER_ASSIGNED -> PICKED_UP -> DEPOT_RECEIPT_ENTERED
/// -> PAYOUT_SPLIT -> PAYOUT_PAID. Illegal transition = DENY + log.
/// No skipping states. One backward transition exists, added at
/// task 066 (SIM RUN 4 FIX): Cancel from DRIVER_ASSIGNED back to
/// LOT_POSTED, so a cancelled lot can be reassigned. Cancel is
/// NOT allowed after pickup — once the driver has the cans, the
/// lot cannot return (that needs a return/escrow flow, out of
/// scope). Every other backward move is still illegal.

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum LotState {
    LotPosted,
    DriverAssigned,
    PickedUp,
    DepotReceiptEntered,
    PayoutSplit,
    PayoutPaid,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum StateEvent {
    Assign,
    PickUp,
    EnterReceipt,
    SplitPayout,
    Pay,
    /// Task 066: driver cancels before pickup. Only legal from
    /// DriverAssigned; returns the lot to LotPosted for reassign.
    Cancel,
}

#[derive(Debug, PartialEq)]
pub enum TransitionResult {
    Allow(LotState),
    Deny(String),
}

pub struct StateMachine;

impl StateMachine {
    /// Pure function: next state for (current, event), or DENY with reason.
    pub fn transition(current: LotState, event: StateEvent) -> TransitionResult {
        match (current, event) {
            (LotState::LotPosted, StateEvent::Assign) => {
                TransitionResult::Allow(LotState::DriverAssigned)
            }
            (LotState::DriverAssigned, StateEvent::PickUp) => {
                TransitionResult::Allow(LotState::PickedUp)
            }
            (LotState::PickedUp, StateEvent::EnterReceipt) => {
                TransitionResult::Allow(LotState::DepotReceiptEntered)
            }
            (LotState::DepotReceiptEntered, StateEvent::SplitPayout) => {
                TransitionResult::Allow(LotState::PayoutSplit)
            }
            (LotState::PayoutSplit, StateEvent::Pay) => {
                TransitionResult::Allow(LotState::PayoutPaid)
            }
            // Task 066: the ONLY backward transition. A cancelled
            // lot returns to LotPosted so it can be reassigned.
            (LotState::DriverAssigned, StateEvent::Cancel) => {
                TransitionResult::Allow(LotState::LotPosted)
            }
            // All other transitions are illegal.
            (state, event) => TransitionResult::Deny(format!(
                "Illegal transition: cannot {:?} while in state {:?}",
                event, state
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_legal_transitions() {
        assert_eq!(
            StateMachine::transition(LotState::LotPosted, StateEvent::Assign),
            TransitionResult::Allow(LotState::DriverAssigned)
        );
        assert_eq!(
            StateMachine::transition(LotState::DriverAssigned, StateEvent::PickUp),
            TransitionResult::Allow(LotState::PickedUp)
        );
        assert_eq!(
            StateMachine::transition(LotState::PickedUp, StateEvent::EnterReceipt),
            TransitionResult::Allow(LotState::DepotReceiptEntered)
        );
        assert_eq!(
            StateMachine::transition(
                LotState::DepotReceiptEntered,
                StateEvent::SplitPayout
            ),
            TransitionResult::Allow(LotState::PayoutSplit)
        );
        assert_eq!(
            StateMachine::transition(LotState::PayoutSplit, StateEvent::Pay),
            TransitionResult::Allow(LotState::PayoutPaid)
        );
    }

    #[test]
    fn test_illegal_transitions() {
        // Cannot pay before the payout is split.
        assert!(matches!(
            StateMachine::transition(LotState::LotPosted, StateEvent::Pay),
            TransitionResult::Deny(_)
        ));
        // Cannot pick up before assignment.
        assert!(matches!(
            StateMachine::transition(LotState::LotPosted, StateEvent::PickUp),
            TransitionResult::Deny(_)
        ));
        // Cannot enter a receipt before pickup.
        assert!(matches!(
            StateMachine::transition(LotState::DriverAssigned, StateEvent::EnterReceipt),
            TransitionResult::Deny(_)
        ));
        // Cannot split before the receipt is entered.
        assert!(matches!(
            StateMachine::transition(LotState::PickedUp, StateEvent::SplitPayout),
            TransitionResult::Deny(_)
        ));
        // Cannot re-assign after the payout is split.
        assert!(matches!(
            StateMachine::transition(LotState::PayoutSplit, StateEvent::Assign),
            TransitionResult::Deny(_)
        ));
        // Terminal state: nothing leaves PAYOUT_PAID.
        assert!(matches!(
            StateMachine::transition(LotState::PayoutPaid, StateEvent::Pay),
            TransitionResult::Deny(_)
        ));
    }

    #[test]
    fn test_cancel_returns_to_posted() {
        // Task 066: the run-4 fix. A cancelled lot returns to
        // LotPosted so it can be reassigned.
        assert_eq!(
            StateMachine::transition(LotState::DriverAssigned, StateEvent::Cancel),
            TransitionResult::Allow(LotState::LotPosted)
        );
        // And the returned lot can be assigned again.
        assert_eq!(
            StateMachine::transition(LotState::LotPosted, StateEvent::Assign),
            TransitionResult::Allow(LotState::DriverAssigned)
        );
    }

    #[test]
    fn test_cancel_only_from_assigned() {
        // Task 066: Cancel is legal ONLY from DriverAssigned.
        // No lot to cancel before assignment.
        assert!(matches!(
            StateMachine::transition(LotState::LotPosted, StateEvent::Cancel),
            TransitionResult::Deny(_)
        ));
        // After pickup the driver has the cans — no cancel.
        assert!(matches!(
            StateMachine::transition(LotState::PickedUp, StateEvent::Cancel),
            TransitionResult::Deny(_)
        ));
    }

    #[test]
    fn test_full_run() {
        // Walk the whole chain; every step ALLOWs.
        let mut s = LotState::LotPosted;
        for (ev, next) in [
            (StateEvent::Assign, LotState::DriverAssigned),
            (StateEvent::PickUp, LotState::PickedUp),
            (StateEvent::EnterReceipt, LotState::DepotReceiptEntered),
            (StateEvent::SplitPayout, LotState::PayoutSplit),
            (StateEvent::Pay, LotState::PayoutPaid),
        ] {
            match StateMachine::transition(s, ev) {
                TransitionResult::Allow(n) => {
                    assert_eq!(n, next);
                    s = n;
                }
                TransitionResult::Deny(reason) => panic!("unexpected DENY: {}", reason),
            }
        }
        assert_eq!(s, LotState::PayoutPaid);
    }
}
