//! Why an event is refused in a state. A refusal changes nothing: the session stays where it is.
//!
//! Pattern: Value Object (a reason as a closed value, never text).

/// An event the state does not take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// A turn is running or a handoff is under way: one thing at a time.
    Busy,
    /// A handoff is due and goes first; a message waits.
    HandoffFirst,
    /// There is nothing to stop.
    NothingToStop,
    /// A running turn must be stopped before a restart.
    StopFirst,
    /// The event does not belong to this state.
    NotNow,
}
