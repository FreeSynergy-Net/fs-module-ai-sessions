# fs-module-ai-sessions

The module that runs the sessions of AI instances: state machine, restart, automatic handoff and links to tasks, with no user interface.

This first head is the pure core (`crates/fs-module-ai-sessions`): the states as objects of one trait, the one transition table, the handoff clock with an injected clock, and the restart of an account one instance after the other. It talks to no model, reads no account and draws nothing; the transport, the instance and the person are ports of later heads.

Developed with AI participation (Claude Code), named openly.
