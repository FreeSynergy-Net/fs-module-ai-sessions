//! What can happen to a session: the words of the holder, the end of a turn, the tick of the module's timer and the stored handoff.
//!
//! Pattern: Command objects as plain values (a closed set, every use matches it without a wildcard).

/// One thing that happens to a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// The holder (or a task) sends a message: a turn starts.
    Message,
    /// The turn that ran has ended.
    TurnEnded,
    /// The module's timer looks at the clock (the AI never fires it).
    Tick,
    /// The ONE fixed "write your handoff" turn has been sent.
    HandoffTurnSent,
    /// The handoff is stored in the instance's notebook.
    HandoffStored,
    /// The holder presses STOP.
    StopPressed,
    /// The stop is done (the running work ended).
    Stopped,
    /// The holder presses Restart for this instance.
    RestartPressed,
}
