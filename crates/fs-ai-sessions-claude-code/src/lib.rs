//! The Claude Code bridge of the AI sessions (card AI-2): a text-only transport over the installed `claude` in print mode, one child
//! process per turn. A Strangler Fig adapter, deleted when the API adapters carry the sessions.
//!
//! The seat stays closed: the bridge offers no tool of ours and no MCP server ([`args`]), the child gets a scrubbed environment
//! ([`environment`]), and the bridge refuses to start unless the installed `claude` accepts the flags that close the door
//! ([`start_check`]). What the child prints is read line by line ([`lines`]).
//!
//! Pattern: Adapter (stream-json lines to the events of a turn) + Fail-closed start check.

pub mod args;
pub mod environment;
pub mod lines;
pub mod start_check;
