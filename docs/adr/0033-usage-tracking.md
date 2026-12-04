# ADR 0033 — Token usage from the Claude Code session log
**Status:** Proposed (2026-12-04). Design approved by the maintainer: `docs/superpowers/specs/2026-12-04-usage-intelligence-design.md`.

## Context
Naurix shows no token usage. Claude Code records counts in a local session log that also holds the conversation.

## Spike (2026-12-04, Claude Code 2.1.336, `claude -p`, haiku, sandbox folder)
- `--session-id <uuid>` names the log `<config>/projects/<folder>/<uuid>.jsonl`.
- `user` lines carry `promptId`; `assistant` lines do not and belong to the latest `promptId` in file order.
- `assistant` lines carry `message.id`, `message.model`, `message.usage`, `timestamp`. One reply spans several lines with the same id.
- Subagent replies are in `<uuid>/subagents/agent-*.jsonl`; their `user` lines carry the parent's `promptId`.
- `--resume` and `/compact` keep the same file. No usage line was seen for the compaction call itself.

## Decision
1. Opt-in per agent, off by default; Claude Code only; Unix only.
2. Naurix adds `--session-id` to the launch (a placeholder in the approval fingerprint, as in ADR 0029) and follows that log and its subagent logs. Nothing is added when the launch already resumes, continues or names a session.
3. **Exception for reading:** the log holds prompts and answers. The parser declares only type, promptId, timestamp, message id, model and counts. Content is never held in a typed value, logged, stored or sent to the webview.
4. Counts are stored in SQLite and deleted with their project. Cost is computed when shown.
5. A missing value is "Not reported", never zero.

## Not verified
`/clear` (counting may stop), the interactive TUI, flush timing at exit, whether the log format is stable across versions, Windows, Linux, other agents. Compaction cost is not counted.
