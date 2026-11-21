//! VanCan — simulation-only dispatch + payout library.
//! Modules live in the task-011 folders, mapped here via #[path].

#[path = "../dispatch/dispatch.rs"]
pub mod dispatch;

#[path = "../dispatch/state.rs"]
pub mod state;

#[path = "../dispatch/oracle_gates.rs"]
pub mod oracle_gates;

#[path = "../payout/payout.rs"]
pub mod payout;
