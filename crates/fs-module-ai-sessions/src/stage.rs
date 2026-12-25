//! The states of a session as objects of one trait: a new state is a new object, and the whole table of transitions is read here.
//!
//! Pattern: State (each object knows the events it takes and the object it becomes). Deviation: none.

use std::fmt::Debug;

use crate::{Event, Facts, Refusal};

/// The name of a state, for a window, a log or a row (a closed value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StageName {
    /// The instance exists, no session runs.
    Ready,
    /// A turn runs.
    Working,
    /// The turn ended; the cache clock runs.
    Idle,
    /// The cache end is near and something was written: the handoff is due.
    HandoffDue,
    /// The one fixed handoff turn runs.
    HandingOff,
    /// The context is dropped; nothing is billed while waiting.
    Cleared,
    /// The holder pressed Restart; the handoff turn has not been sent yet.
    Restarting,
    /// The holder pressed STOP; the running work ends.
    Stopping,
}

/// One state of a session.
pub trait Stage: Send + Sync + Debug {
    /// The name of this state.
    fn name(&self) -> StageName;

    /// The state this one becomes on `event` (the same state when nothing changes), or why the event is refused here.
    ///
    /// # Errors
    /// [`Refusal`]: the state does not take the event; nothing changes.
    fn on(&self, event: Event, facts: &Facts) -> Result<Box<dyn Stage>, Refusal>;
}

#[allow(clippy::unnecessary_wraps)] // every state answers `Result`: the call sites read the same in each arm
fn to(stage: impl Stage + 'static) -> Result<Box<dyn Stage>, Refusal> {
    Ok(Box::new(stage))
}

/// Ready: no session.
#[derive(Debug)]
pub(crate) struct Ready;
/// Working: a turn runs.
#[derive(Debug)]
pub(crate) struct Working;
/// Idle: the turn ended, the cache clock runs.
#[derive(Debug)]
pub(crate) struct Idle;
/// HandoffDue: the module must send the handoff turn.
#[derive(Debug)]
pub(crate) struct HandoffDue;
/// HandingOff: the handoff turn runs; `restarting` says a restart waits behind it.
#[derive(Debug)]
pub(crate) struct HandingOff {
    pub(crate) restarting: bool,
}
/// Cleared: the context is dropped; `restarting` says the instance goes on to Ready at the next look.
#[derive(Debug)]
pub(crate) struct Cleared {
    pub(crate) restarting: bool,
}
/// Restarting: the holder pressed Restart.
#[derive(Debug)]
pub(crate) struct Restarting;
/// Stopping: the holder pressed STOP.
#[derive(Debug)]
pub(crate) struct Stopping;

impl Stage for Ready {
    fn name(&self) -> StageName {
        StageName::Ready
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            Event::Message => to(Working),
            // nothing runs, so there is nothing to hand off: a restart of a ready instance changes nothing
            Event::Tick | Event::RestartPressed => to(Ready),
            Event::StopPressed => Err(Refusal::NothingToStop),
            Event::TurnEnded | Event::HandoffTurnSent | Event::HandoffStored | Event::Stopped => {
                Err(Refusal::NotNow)
            }
        }
    }
}

impl Stage for Working {
    fn name(&self) -> StageName {
        StageName::Working
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            Event::TurnEnded => to(Idle),
            Event::StopPressed => to(Stopping),
            Event::Tick => to(Working),
            Event::Message => Err(Refusal::Busy),
            Event::RestartPressed => Err(Refusal::StopFirst),
            Event::HandoffTurnSent | Event::HandoffStored | Event::Stopped => Err(Refusal::NotNow),
        }
    }
}

impl Stage for Idle {
    fn name(&self) -> StageName {
        StageName::Idle
    }
    fn on(&self, event: Event, facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            Event::Message => to(Working),
            // the timer: due only when something was written since the last handoff AND the cache end is near; with nothing new written
            // the instance is simply cleared when the cache has ended
            Event::Tick if facts.written_since_handoff && facts.near_end() => to(HandoffDue),
            Event::Tick if !facts.written_since_handoff && facts.ended() => {
                to(Cleared { restarting: false })
            }
            Event::Tick => to(Idle),
            Event::StopPressed => to(Stopping),
            Event::RestartPressed if facts.written_since_handoff => to(Restarting),
            // nothing was written since the last handoff: the restart needs no handoff turn
            Event::RestartPressed => to(Cleared { restarting: true }),
            Event::TurnEnded | Event::HandoffTurnSent | Event::HandoffStored | Event::Stopped => {
                Err(Refusal::NotNow)
            }
        }
    }
}

impl Stage for HandoffDue {
    fn name(&self) -> StageName {
        StageName::HandoffDue
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            Event::HandoffTurnSent => to(HandingOff { restarting: false }),
            Event::Tick => to(HandoffDue),
            Event::Message => Err(Refusal::HandoffFirst),
            Event::StopPressed => to(Stopping),
            Event::RestartPressed => to(Restarting),
            Event::TurnEnded | Event::HandoffStored | Event::Stopped => Err(Refusal::NotNow),
        }
    }
}

impl Stage for HandingOff {
    fn name(&self) -> StageName {
        StageName::HandingOff
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            Event::HandoffStored => to(Cleared {
                restarting: self.restarting,
            }),
            Event::Tick => to(HandingOff {
                restarting: self.restarting,
            }),
            Event::StopPressed => to(Stopping),
            Event::Message | Event::RestartPressed => Err(Refusal::Busy),
            Event::TurnEnded | Event::HandoffTurnSent | Event::Stopped => Err(Refusal::NotNow),
        }
    }
}

impl Stage for Cleared {
    fn name(&self) -> StageName {
        StageName::Cleared
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            // the new session starts under the same name with its instructions, skills and the handoff
            Event::Message if !self.restarting => to(Working),
            Event::Message => Err(Refusal::Busy),
            // a restart ends here: the instance is ready again at the next look
            Event::Tick if self.restarting => to(Ready),
            Event::Tick => to(Cleared { restarting: false }),
            Event::RestartPressed => to(Ready),
            Event::StopPressed => Err(Refusal::NothingToStop),
            Event::TurnEnded | Event::HandoffTurnSent | Event::HandoffStored | Event::Stopped => {
                Err(Refusal::NotNow)
            }
        }
    }
}

impl Stage for Restarting {
    fn name(&self) -> StageName {
        StageName::Restarting
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            Event::HandoffTurnSent => to(HandingOff { restarting: true }),
            Event::Tick => to(Restarting),
            Event::StopPressed => to(Stopping),
            Event::Message | Event::RestartPressed => Err(Refusal::Busy),
            Event::TurnEnded | Event::HandoffStored | Event::Stopped => Err(Refusal::NotNow),
        }
    }
}

impl Stage for Stopping {
    fn name(&self) -> StageName {
        StageName::Stopping
    }
    fn on(&self, event: Event, _facts: &Facts) -> Result<Box<dyn Stage>, Refusal> {
        match event {
            // STOP never asks for a handoff: the last notes stay
            Event::Stopped => to(Ready),
            Event::Tick => to(Stopping),
            Event::Message | Event::RestartPressed | Event::StopPressed => Err(Refusal::Busy),
            Event::TurnEnded | Event::HandoffTurnSent | Event::HandoffStored => {
                Err(Refusal::NotNow)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! The two lines of the table that the whole session cannot reach (an Idle state with nothing written): asked of the state itself.

    use fs_kernel_types::Utc;

    use super::*;

    fn facts(written: bool, now: i64) -> Facts {
        Facts {
            now: Utc::from_millis(now),
            cache_ends: Some(Utc::from_millis(600_000)),
            margin_ms: 60_000,
            written_since_handoff: written,
        }
    }

    #[test]
    fn idle_with_nothing_written_is_cleared_only_when_the_cache_has_ended_and_never_due() {
        let near = facts(false, 580_000);
        assert_eq!(
            Idle.on(Event::Tick, &near).unwrap().name(),
            StageName::Idle,
            "near the end, nothing written: no handoff"
        );
        let ended = facts(false, 600_000);
        assert_eq!(
            Idle.on(Event::Tick, &ended).unwrap().name(),
            StageName::Cleared
        );
    }

    #[test]
    fn a_restart_of_an_idle_instance_with_nothing_written_skips_the_handoff() {
        let next = Idle.on(Event::RestartPressed, &facts(false, 0)).unwrap();
        assert_eq!(next.name(), StageName::Cleared);
        assert_eq!(
            next.on(Event::Tick, &facts(false, 0)).unwrap().name(),
            StageName::Ready
        );
    }
}
