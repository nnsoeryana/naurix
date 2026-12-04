# Usage & Cost Intelligence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Show Claude Code token usage and estimated cost per prompt, session, project and across projects.

**Architecture:** Core adds `--session-id` to an opted-in launch, follows that one log, normalizes the counts into a `usage_events` table, and serves one aggregation query layer. Tauri passes it through; React draws badge, panel and Usage page.

**Tech Stack:** Rust (rusqlite, serde, sha2), Tauri 2, React 19, zustand, Tailwind 4. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-04-usage-intelligence-design.md` (mockup beside it).

## Global Constraints
- Never persist or log prompt, reply, tool input or source content.
- Missing value is `null` in data and "Not reported" in UI, never 0.
- Off by default, per agent. With it off, the launch is byte-identical to today.
- Core holds the logic; `src-tauri` only adapts. OS differences go in `platform.rs` or behind `cfg`. Unix only until verified elsewhere.
- Migrations are appended, never edited.
- Cost is labelled "estimated". Prices come only from the official pricing page, with a "prices as of" date.
- Existing theme variables only; colour is never the only cue.
- Commits carry no Co-Authored-By trailer or other Claude attribution.
- Every Rust task ends green on `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; every UI task on `pnpm typecheck && pnpm test`.

## Review Focus
1. The same reply on several lines: counted once (Task 2).
2. A line half-written when read: kept for the next poll, not dropped or double-read (Task 3).
3. Launch args already containing `--resume`, `-r`, `--continue`, `-c` or `--session-id`: nothing added, "Not reported" (Task 4).
4. Claude writes its last usage just before exit: a final read after exit captures it (Task 4).
5. Totals mixing priced and unpriced models: marked partial, not understated silently (Task 6).

---

## Phase 1 (P0): collection and session usage

### Task 1: ADR 0033 and spike
**Files:** Create `docs/adr/0033-usage-tracking.md`, `crates/core/tests/fixtures/usage/session.jsonl`; Modify `docs/adr/README.md`.
- [ ] **Step 1:** Ask the maintainer before spending real `claude` calls.
- [ ] **Step 2:** In a sandbox folder run Claude Code with `--session-id <uuid>`. Record: log path; which entry starts a prompt (field names only); where subagent usage goes; effect of `/clear` and compaction; whether the log is flushed before exit.
- [ ] **Step 3:** Write the ADR: opt-in, the read-only exception for the log, fields read, spike results with version, what stays unverified.
- [ ] **Step 4:** Hand-write the fixture with invented text and the real shape, including one reply spread over three lines and the marker string `SECRET-PROMPT`.
- [ ] **Step 5:** If a finding contradicts the spec (no usable file, subagent usage unreachable, prompts not groupable), stop and report. Otherwise get ADR approval, then commit `docs: ADR 0033 usage tracking`.

### Task 2: Parser
**Files:** Create `crates/core/src/usage/mod.rs`, `crates/core/src/usage/claude.rs`, `crates/core/tests/usage.rs`; Modify `crates/core/src/lib.rs`.
**Produces:**
- `usage::Counts { input, output, cache_read, cache_write: Option<u64> }`
- `usage::UsageRecord { message_id: String, model: Option<String>, at: String, prompt: u32, counts: Counts }`
- `usage::claude::Parser::default()`, `fn line(&mut self, line: &str) -> Option<UsageRecord>`
- [ ] **Step 1:** Tests over the fixture: `repeated_lines_count_once` (records collected by `message_id` equal the number of distinct ids); `missing_count_is_none_not_zero`; `malformed_and_unknown_lines_are_ignored`; `prompt_number_increments_on_user_text_not_tool_result`; `no_content_in_records` (`!format!("{records:?}").contains("SECRET-PROMPT")`).
- [ ] **Step 2:** Run `cargo test -p naurix-core --test usage`; expect compile failure.
- [ ] **Step 3:** Implement with serde structs that declare only the needed fields. A repeated `message_id` returns a record again (storage upserts). Prompt rule as recorded in ADR 0033.
- [ ] **Step 4:** Run the tests; expect pass.
- [ ] **Step 5:** Commit `feat(usage): parse Claude Code usage counts`.

### Task 3: Store and log follower
**Files:** Create `crates/core/src/usage/store.rs`, `crates/core/src/usage/follow.rs`; Modify `crates/core/src/persistence/mod.rs` (append migration); Test `crates/core/tests/usage.rs`.
**Consumes:** Task 2 types.
**Produces:**
- Table `usage_events(session_id TEXT REFERENCES sessions(id) ON DELETE CASCADE, workspace_id TEXT REFERENCES workspaces(id) ON DELETE CASCADE, agent_id TEXT, message_id TEXT, model TEXT, at TEXT, prompt INTEGER, input INTEGER, output INTEGER, cache_read INTEGER, cache_write INTEGER, PRIMARY KEY(session_id, message_id))`, indexed on `(workspace_id, at)` and `(at)`.
- `UsageStore::new(&Db)`, `fn upsert(&self, session_id: &str, workspace_id: &str, agent_id: &str, r: &UsageRecord) -> Result<(), DbError>`
- `LogFollower::new(projects_dir: PathBuf, log_id: String)`, `fn poll(&mut self) -> Vec<UsageRecord>`
- [ ] **Step 1:** Tests: `upsert_twice_keeps_one_row`; `removing_workspace_removes_usage`; `follower_finds_file_in_any_project_folder`; `partial_line_is_read_once_when_completed`; `oversize_line_is_skipped_and_following_continues`; `missing_file_yields_nothing`.
- [ ] **Step 2:** Run; expect failure.
- [ ] **Step 3:** Implement. Find `<projects_dir>/*/<log_id>.jsonl` (no folder-name encoding assumed); read incrementally by offset; drop lines over 1 MiB without buffering them.
- [ ] **Step 4:** Run; expect pass.
- [ ] **Step 5:** Commit `feat(usage): store usage events and follow the session log`.

### Task 4: Opt-in launch wiring
**Files:** Modify `crates/core/src/agents/behavior.rs`, `agents/adapter.rs` (`Feature::UsageReport`, Verified with Task 1 evidence), `settings.rs`, `session/mod.rs`, `events.rs`, `platform.rs`, `src-tauri/src/agent.rs`, `workflow.rs`, `events.rs`; Test `crates/core/tests/usage.rs`.
**Consumes:** `LogFollower`, `UsageStore`.
**Produces:**
- `signals`-style constant `usage::LOG_ID_PLACEHOLDER: &str = "{naurix-usage-log}"`
- `AgentAdapter::usage_args(&self, existing: &[String]) -> Option<Vec<String>>` returning `["--session-id", LOG_ID_PLACEHOLDER]`
- `usage::new_log_id() -> String` (UUID v4 shape from `sha2` of `new_id()`; an identifier, not a secret)
- Setting `agents.usage_tracking: Vec<String>`, `Agents::usage_enabled(id) -> bool`
- `platform::claude_projects_dir() -> PathBuf` (`CLAUDE_CONFIG_DIR` or `~/.claude`, then `projects`)
- `SessionManager::watch_usage(self: &Arc<Self>, id: SessionId, follower: LogFollower) -> Result<(), SessionError>`
- `SessionInfo.record_id: String` (the database session id)
- `Event::UsageChanged { session: SessionId, workspace_id: String }`, emitted to the webview as `usage://changed` with `{session, recordId, workspaceId}` (the variant also carries `record_id: String`; the webview learns each running session's record id from this event and from the session list)
- [ ] **Step 1:** Tests: `off_by_default_launch_unchanged`; `resume_or_continue_args_add_nothing` (each of the five flags, also `--resume=x`); `fingerprint_stable_across_log_ids`; `log_id_is_uuid_shaped_and_unique`; `fake_agent_usage_reaches_store`; `final_read_after_exit`.
- [ ] **Step 2:** Run; expect failure.
- [ ] **Step 3:** Implement following the status-spool pattern in `build_launch` and `watch_status`. Unlike status, poll once more after exit.
- [ ] **Step 4:** Run the full Rust checks; expect pass.
- [ ] **Step 5:** Commit `feat(usage): opt-in collection for Claude Code sessions`.

### Task 5: Session queries, toggle, badge and panel
**Files:** Create `src-tauri/src/usage.rs`, `src/features/usage/{api.ts,model.ts,model.test.ts,SessionPanel.tsx}`; Modify `src-tauri/src/lib.rs`, `src/features/settings/{api.ts,api.test.ts,SettingsView.tsx}`, `src/features/agents/AgentSessions.tsx`, `src/state/store.ts`, `src/App.tsx`.
**Produces:**
- Core `UsageStore::session(&self, record_id: &str) -> Result<SessionUsage, DbError>` with `SessionUsage { totals: Totals, models: Vec<String>, prompts: Vec<PromptUsage> }`, `Totals { counts: Counts, total: Option<u64>, partial: bool }`, `PromptUsage { prompt: u32, at: String, totals: Totals }`
- Command `usage_session(record_id: String) -> SessionUsage` (works for running and finished sessions)
- TS `formatTokens(n: number | null): string`
- [ ] **Step 1:** Tests: Rust `session_totals_partial_when_a_count_is_missing`; TS `formatTokens(null) === "Not reported"`, `formatTokens(0) === "0"`, `formatTokens(12400) === "12.4k"`.
- [ ] **Step 2:** Run; expect failure.
- [ ] **Step 3:** Implement. Settings row text states that Naurix reads Claude Code's session log and keeps only counts, model and time, and that the launch must be reviewed again. Badge is its own button (not nested in the reveal button); it opens the panel with agent, model, duration, counts, total and prompt history. Refresh on `usage://changed`.
- [ ] **Step 4:** Run all checks; expect pass. Open the app and check badge and panel in dark and light.
- [ ] **Step 5:** Commit `feat(usage): session usage badge and panel`.

## Phase 2 (P0 project totals, P1 dashboard)

### Task 6: Aggregation and cost
**Files:** Create `crates/core/src/usage/{query.rs,price.rs}`; Modify `src-tauri/src/usage.rs`, `crates/core/src/settings.rs`, `SessionPanel.tsx`, `SettingsView.tsx`; Test `crates/core/tests/usage.rs`.
**Produces:**
- `Filter { workspace_id: Option<String>, since: Option<String>, until: Option<String>, agent_id: Option<String>, model: Option<String> }`
- `UsageStore::report(&self, f: &Filter, prices: &Prices, page: u32) -> Result<Report, DbError>` where `Report { totals: Totals, sessions: u64, cost: Cost, by_agent, by_model, by_project: Vec<Group>, series: Vec<Bucket>, rows: Vec<Row>, more: bool }`; page size 100; buckets are hourly for ranges up to 24 h, else daily
- `Price { model: String, input, output, cache_read, cache_write: f64 }` (USD per million), `Prices { as_of: String, list: Vec<Price> }`, `Cost { usd: Option<f64>, partial: bool }`
- Command `usage_report(filter, page) -> Report`; `SessionUsage` gains `cost: Cost`
- [ ] **Step 1:** Tests: `report_matches_sum_of_session_totals`; `each_filter_narrows`; `unknown_model_cost_is_none`; `mixed_pricing_is_partial`; `negative_or_nan_price_rejected`; `rows_page_at_100`.
- [ ] **Step 2:** Run; expect failure.
- [ ] **Step 3:** Implement. Fetch default prices from the official pricing page at this step and record the date and URL; match model ids exactly. Add a price table editor in Settings.
- [ ] **Step 4:** Run all checks; expect pass.
- [ ] **Step 5:** Commit `feat(usage): aggregation and estimated cost`.

### Task 7: Usage page
**Files:** Create `src/features/usage/{UsageView.tsx,Charts.tsx}`; Modify `src/state/store.ts` (`View` gains `"usage"`), `src/App.tsx`, `src/features/workspaces/Sidebar.tsx`, `src/components/icons.tsx`, `model.ts`, `model.test.ts`.
**Consumes:** `usage_report`.
**Produces:** `rangeFor(preset: "24h"|"7d"|"30d"|"90d"|"custom", now: Date, custom?: {from: string; to: string}): {since: string; until: string | null}`
- [ ] **Step 1:** Tests: each preset's `since`; custom end date includes that whole local day; end before start yields an empty range.
- [ ] **Step 2:** Run; expect failure.
- [ ] **Step 3:** Implement as in the mockup: filters (All Projects by default), five cards, sessions count and cost, tokens over time, bars by agent, model and project, paged history (Time, Project, Session, Agent, Model, Input, Output, Cache Read, Cache Write, Total). Choosing a project gives the project view; choosing a session row opens `SessionPanel`. Add the new view to every `showX` condition in `App.tsx`.
- [ ] **Step 4:** Run all checks; look at the page in dark and light, empty and filled.
- [ ] **Step 5:** Commit `feat(usage): global and project usage page`.

### Task 8: Documentation and real run
**Files:** Modify `docs/USER_MANUAL.md`, `docs/AGENT_ADAPTERS.md`, `docs/adr/0033-usage-tracking.md`.
- [ ] **Step 1:** With maintainer approval, run a real Claude Code session from Naurix; compare the totals with the log's distinct replies.
- [ ] **Step 2:** Search the database for a unique phrase typed in that session; expect no match.
- [ ] **Step 3:** Document behaviour and what was not verified. Commit `docs: usage tracking`.
