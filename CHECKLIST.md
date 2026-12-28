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
- [ ] AI-4 head 2, part b (28.12.2026): the natives of the namespace `ai-sessions.*` (send, stop, restart, restart-all and the module's own tick) as a small service behind its own door, wrapping the pure core of head 1, with the kit rows: an instance changing its own session is refused, every word is `human_only` and the kind says `ai_access = "no"`, the stage is never written by a record word. Part a (this head) declares the sheet and the words as data only; the service waits for the host's native route (CUT-object-layer D1) and C2's patch table.
- [ ] German texts of the module (`texts/de.mf2`): helper translation, card.
- [ ] Validation (28.12.2026): the green branch check of part a ran with `blueprint: off`, so NO validator read `commands.toml` yet (a branch run proves only that the file exists). The blueprint check runs only when the caller says `with: blueprint: warn` AND the repo has a `scaffold.toml` (read from check.yml of tool 07eef3e2); this repo has neither yet: add both before part b and read its output on `commands.toml`. The neutral check (default warn) reads names, types and units only.
- [ ] AI-4 part b kit row (A1 K1, row 11786): a row that an AI caller is refused THROUGH THE DOOR on each of the four `ai-sessions.*` words. The commands name the object `AiSession`, not the kind key, so "the ceiling of the kind covers its words" is not assumed: it is proven by this row (red first).
