//! What a transition may look at besides the event: the clock, the cache end and the margin. All of them are values handed in; nothing
//! here reads a clock or a setting.
//!
//! Pattern: Value Object (immutable facts of one decision).

use fs_kernel_types::Utc;

/// The facts of one decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The instant now, from the injected clock.
    pub now: Utc,
    /// When the cache written by the last turn ends (from the transport's `cache_life`); `None`: the transport tells none, so no timer
    /// ever fires (the session never clears itself on a guess).
    pub cache_ends: Option<Utc>,
    /// How long before the cache end the handoff is due, in milliseconds (DATA of the role profile, never a constant here). Never negative.
    pub margin_ms: u64,
    /// Whether the session has turns after its last handoff ("something was written").
    pub written_since_handoff: bool,
}

impl Facts {
    /// Whether the cache end is within the margin (or already passed) at `now`.
    #[must_use]
    pub fn near_end(&self) -> bool {
        self.cache_ends.is_some_and(|end| {
            self.now.millis()
                >= end
                    .millis()
                    .saturating_sub(i64::try_from(self.margin_ms).unwrap_or(i64::MAX))
        })
    }

    /// Whether the cache has ended at `now`.
    #[must_use]
    pub fn ended(&self) -> bool {
        self.cache_ends
            .is_some_and(|end| self.now.millis() >= end.millis())
    }
}
