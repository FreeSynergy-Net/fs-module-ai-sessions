//! "Restart all": the instances of one account restart one after the other, each with its own handoff.
//!
//! Pattern: Iterator over a queue with one in flight. Only the order and the one-at-a-time rule live here; each instance's own session
//! does its handoff.

use std::collections::VecDeque;

/// The reference of one instance (the object id text of the instance; the module reads no account data).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceRef(String);

impl InstanceRef {
    /// An instance by its reference text.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The reference text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `done` was called while no restart was under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NothingInFlight;

/// A restart of every instance of an account, in order, one in flight at a time.
#[derive(Debug)]
pub struct RestartAll {
    waiting: VecDeque<InstanceRef>,
    current: Option<InstanceRef>,
}

impl RestartAll {
    /// A restart of `instances` in the order given; an instance named twice restarts once (its first place).
    #[must_use]
    pub fn new(instances: impl IntoIterator<Item = InstanceRef>) -> Self {
        let mut waiting: VecDeque<InstanceRef> = VecDeque::new();
        for instance in instances {
            if !waiting.contains(&instance) {
                waiting.push_back(instance);
            }
        }
        Self {
            waiting,
            current: None,
        }
    }

    /// The instance whose restart is under way, if any.
    #[must_use]
    pub fn current(&self) -> Option<&InstanceRef> {
        self.current.as_ref()
    }

    /// The next instance to restart: `None` while one is still in flight (one at a time) and when all are done.
    pub fn start_next(&mut self) -> Option<InstanceRef> {
        if self.current.is_some() {
            return None;
        }
        self.current = self.waiting.pop_front();
        self.current.clone()
    }

    /// The instance in flight is ready again (its own handoff is done); the next one may start.
    ///
    /// # Errors
    /// [`NothingInFlight`]: no restart is under way.
    pub fn done(&mut self) -> Result<InstanceRef, NothingInFlight> {
        self.current.take().ok_or(NothingInFlight)
    }

    /// Whether every instance has been restarted.
    #[must_use]
    pub fn finished(&self) -> bool {
        self.current.is_none() && self.waiting.is_empty()
    }
}
