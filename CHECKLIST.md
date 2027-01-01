# Checklist: fs-module-ai-sessions

This repo is the module that runs AI sessions: state machine, restart, automatic handoff and links to tasks, with no user interface.

- [ ] AI-4 (head 1 local, pure core with rows t1-t11; head 2 module shell on the object host with the `session` kind and the words, `human_only` marks, read-only default profile and the self-change row; head 3 @-context and the rules setting): session state machine, restart of an instance and of an account, automatic handoff, tasks passed to fs-tasks (no UI) - waits for AI-2 (Claude Code bridge) and AI-3a/AI-3b (person and account objects)
- [ ] AI-5: format kinds `claude-md`, `agents-md` and `agent-skill`: import first data files and export them back (no storage code) - waits for AI-3a (person object) and the format directory
- [ ] AI-7: Anthropic API adapter with the conformance kit green - waits for AI-1 (LLM contract); AI-0 may replace this repo by a pinned existing crate behind our trait; the user decides whether the API path is wanted (moved here from fs-lib-llm-anthropic, 25.12.)
- [ ] AI-7: OpenAI API adapter with the conformance kit green - waits for AI-1 (LLM contract); AI-0 may replace this repo by a pinned existing crate behind our trait; the user decides whether the API path is wanted (moved here from fs-lib-llm-openai, 25.12.)
- [ ] 21.12. OpenAI-compatible adapter · Covers OpenAI and compatible local servers (llama.cpp, Qwen, vLLM) (moved here from fs-lib-llm-openai, 25.12.)
- [ ] AI-2: bridge to Claude Code (subscription path) with the conformance kit green - waits for AI-1 (LLM contract in fs-kernel-interfaces) (moved here from fs-lib-llm-claude-code, 25.12.)
- [ ] 21.12. Claude Code bridge adapter for subscription use · Drives the installed Claude Code headless as a transport; deleted when no longer needed (moved here from fs-lib-llm-claude-code, 25.12.)

Prepared with the help of an AI assistant (Claude).
- [ ] First landing: standard files (check, release and windows callers, `.fs` manifest, the standard check) are the first-landing step of the tool; this head adds the code only.
- [ ] 01.01.2027 Old stock of the gate `frozen-dependency` (data/gate-stock.toml of fs-tool-release, repository_id 1491461852): this repo depends on crates of frozen repos and the list allows exactly these places (it may only shrink): fs-kernel-types: fs-kernel-types. Move each dependency to the crate that replaced the frozen one; when a place is gone the gate prints GONE and the entry is struck in a tool head. A NEW dependency on a frozen repo is red.
