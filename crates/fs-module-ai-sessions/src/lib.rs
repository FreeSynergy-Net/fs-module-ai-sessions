//! `fs-module-ai-sessions`: the life of one AI instance's session. This head holds the PURE CORE: the states, the one transition
//! table, the handoff clock and the one-by-one restart of an account. It talks to no model, reads no account and draws nothing: the
//! transport, the instance and the person are ports of later heads.
//!
//! Pattern: State (one trait, one object per state: a new state is a new object) + Strategy for the clock (injected, never the system
//! clock inside). Written with AI help (Claude Sonnet 5.5), named openly. Interface status: draft.
//!
//! The rules (CUT-ai-actors section 4, kept as rows in `tests/`):
//! 1. A message starts a turn; a turn ends in Idle, and the cache clock runs.
//! 2. The module's timer, never the AI, moves Idle to HandoffDue: only when something was written since the last handoff and the cache
//!    end is within the margin; with nothing new written the instance is simply Cleared when the cache ends.
//! 3. A handoff is ONE fixed turn; when it is stored the context is Cleared and a new session under the same name starts with the
//!    handoff.
//! 4. STOP never asks for a handoff; the last notes stay.
//! 5. Restart of an account is one instance after the other, each with its own handoff.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod event;
mod facts;
mod refusal;
mod restart;
mod session;
mod stage;

pub use event::Event;
pub use facts::Facts;
pub use refusal::Refusal;
pub use restart::{InstanceRef, NothingInFlight, RestartAll};
pub use session::Session;
pub use stage::{Stage, StageName};
