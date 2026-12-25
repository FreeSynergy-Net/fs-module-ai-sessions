//! One session: its state, the "something was written" flag and the one place that settles an event with the injected clock.
//!
//! Pattern: Context of the State pattern. The clock is injected (`fs_kernel_types::Clock`); nothing here reads the system time.

use fs_kernel_types::{Clock, Utc};

use crate::stage::Ready;
use crate::{Event, Facts, Refusal, Stage, StageName};

/// The session of ONE instance.
#[derive(Debug)]
pub struct Session {
    stage: Box<dyn Stage>,
    written_since_handoff: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// A session of an instance that exists and has no session yet (Ready; nothing written).
    #[must_use]
    pub fn new() -> Self {
        Self {
            stage: Box::new(Ready),
            written_since_handoff: false,
        }
    }

    /// The state now.
    #[must_use]
    pub fn stage(&self) -> StageName {
        self.stage.name()
    }

    /// Whether the session has turns after its last handoff.
    #[must_use]
    pub fn written_since_handoff(&self) -> bool {
        self.written_since_handoff
    }

    /// Apply `event` at the instant of `clock`; `cache_ends` and `margin_ms` come from the transport's cache life and the role profile.
    /// A restart that reaches Cleared goes on to Ready in the same call.
    ///
    /// # Errors
    /// [`Refusal`]: the state does not take the event; the session is unchanged.
    pub fn handle(
        &mut self,
        event: Event,
        clock: &dyn Clock,
        cache_ends: Option<Utc>,
        margin_ms: u64,
    ) -> Result<StageName, Refusal> {
        let facts = Facts {
            now: clock.now(),
            cache_ends,
            margin_ms,
            written_since_handoff: self.written_since_handoff,
        };
        let mut next = self.stage.on(event, &facts)?;
        // a restart ends at Cleared: the instance is ready again in the same step
        if next.name() == StageName::Cleared && event != Event::Tick {
            let settled = next.on(Event::Tick, &facts)?;
            if settled.name() == StageName::Ready {
                next = settled;
            }
        }
        // what changed in the session itself, only after every step has been accepted: a finished turn is something written; a
        // stored handoff empties it
        match event {
            Event::TurnEnded => self.written_since_handoff = true,
            Event::HandoffStored => self.written_since_handoff = false,
            _ => {}
        }
        self.stage = next;
        Ok(self.stage.name())
    }
}
