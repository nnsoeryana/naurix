# AI Usage & Cost Intelligence: design

Date: 2026-12-04. Status: **draft, awaiting maintainer approval**. Mockup: `2026-12-04-usage-mockup.html`.

## Intent
Show how agents consume tokens per prompt, session, project and across projects, so a developer can see which agents and models use the most.

## Goals
- P0: collection and session usage (badge, side panel, history). Then project totals.
- P1: global Usage page with filters, history table and charts.
- One store and one aggregation layer for all three levels.

## Non-goals
Budgets, alerts, plan-limit tracking, export, backfill of sessions run before the feature was on, sessions run outside Naurix, cloud sync.

## Anti-goals (any of these is a failure)
- Prompt, reply, tool input or source content saved or logged.
- A missing value shown as zero, or an estimate shown as a bill.
- Totals that double-count.
- The terminal depending on this feature.

## Approaches
| | Trade-off |
|---|---|
| **A. Read Claude Code's session log** (chosen by the maintainer) | Per-reply detail, no server. The log holds the conversation and its format is not a public contract. |
| B. Telemetry export | Official, but needs a local listening port. |
| C. Status line command | Light, but may displace the user's status line and is less precise. |

## Constraints and findings (Claude Code 2.1.336, checked 2026-12-04)
- `claude --session-id <uuid>` exists (from `--help`; not yet run from Naurix).
- Logs are `~/.claude/projects/<folder>/<id>.jsonl`. Assistant entries carry `message.model`, `message.id`, `timestamp`, `version` and `message.usage` with `input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`.
- One reply spans several lines with the same usage (27 lines, 13 ids, in one log). **Deduplicate by `message.id`.**
- Not verified: where subagent usage is written, what `/clear` and compaction do to the file, behaviour with `--resume`/`--continue`.
- Codex is not installed here. Other agents are unverified.
- AGENTS.md: this needs an ADR (0033) first, per-capability verification, and opt-in.

## Design
**Opt-in.** A per-agent Settings toggle, off by default. Its text says Naurix will read Claude Code's session log and keep counts only. This is a stated exception for reading, not for persisting. The ADR must record it.

**Collection.** With the toggle on, Naurix adds `--session-id <new uuid>` at launch (a placeholder in the approval fingerprint, as in ADR 0029) and follows that one file. The parser deserializes only the fields listed above, so content is never held in a typed value or logged. Reads are bounded per line and incremental. If the launch already has `--resume`, `--continue` or `--session-id`, nothing is added and usage is "Not reported".

**Flow.** Adapter -> normalizer -> `usage_events` table -> aggregation queries -> UI. Core only; Tauri passes it through. A change event carries ids only.

**Event.** Naurix session id, workspace id, agent id, model, time, prompt number, message id (unique with session), and four nullable counts. Total is the sum of reported counts; if some are missing it is marked partial.

**Prompt grouping.** A prompt starts at a user entry that is not a tool result; replies after it belong to it. Verify with a fixture before relying on it. The history says "prompt 3", never the text.

**Duration.** Session start to end, or to now while running.

**Cost.** Estimated from a price table the user can edit, with a "prices as of" date. Defaults are filled only from the provider's official pricing page, checked at implementation time. Cache read and write have their own rates. Unknown model: "Not reported". A total that includes unpriced usage is marked partial. Labelled "estimated"; not a subscription bill.

**UI.**
- Agents list: badge with the latest prompt total.
- Badge opens a side panel: counts, agent, model, duration, cost, prompt history. Completed sessions are reached from the Usage page.
- Project: totals, session count, breakdown by agent and model. It is the Usage page filtered to one project.
- Usage page: five token cards, filters (project, 24h/7d/30d/90d/custom, agent, model), tokens over time, usage by agent, model and project, history table.
- Existing theme variables only. Charts are hand-drawn SVG/CSS; no new dependency. Chart colour is never the only cue.

## Builder's calls (mine, not yet confirmed)
- Removing a project deletes its usage records, as it does session metadata.
- Records are kept until then; no automatic expiry.
- Counts are stored; cost is computed when shown, so editing a price changes past estimates.
- Bars instead of the reference's donuts and gauge: easier to compare and label.
- Times are stored in UTC and shown local. The table is paged.

## Tests
Fixture logs with invented content: deduplication, missing fields, malformed and oversize lines, partial writes, no content in the database or logs, launch unchanged with the toggle off, aggregation matching across all three levels.

## Open
The maintainer's request was cut off in section 5 after "Aggregation Layer -> Session". This design assumes nothing beyond that point.
