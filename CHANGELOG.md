# Changelog

## Unreleased (0.1.0)

- Added (AI-written, Claude Sonnet 5.5): the pure core of AI-4: `Session`, `Stage` with eight state objects (Ready, Working, Idle, HandoffDue, HandingOff, Cleared, Restarting, Stopping), `Event`, `Facts`, `Refusal`, and `RestartAll` (one instance after the other, each once). The clock is injected (`fs_kernel_types::Clock`); the cache end and the margin are values handed in. Rows: `tests/transitions.rs` (t1-t11) and two unit rows for the lines of the table that a whole session cannot reach.
