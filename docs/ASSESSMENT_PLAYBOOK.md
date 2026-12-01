# Frontend assessment playbook

How to use Naurix for a time-boxed frontend coding assessment (for example 180 minutes in a Git repository you do not know, with AI assistants allowed and the repository, including `.git`, as the submission).

Nothing here is a new feature. It combines what Naurix already has:

| Need | Naurix feature | Where it is decided |
|---|---|---|
| A repeatable method (discovery to final review) | Built-in skill `frontend-assessment` | ADR 0016 addendum |
| Stages with status and history | A workflow you create in the Workflows view | ADR 0030 |
| Context shared between agent sessions and tabs | Memory notes per workspace, inserted into an agent | ADR 0031 |
| Git status and diffs | The Git view (read-only) | ADR 0017 |
| Running tests with the exit code as evidence | A custom agent, alone or as a workflow step | ADR 0011, ADR 0032 §7 |

## 1. The evening before

1. **Run a build that includes the skill.** `pnpm tauri dev`, or build the app (README, "Try it"). At startup the built-in skills are copied into the Naurix skill store once. They are **not** linked into any agent yet.
   - *Without rebuilding:* Skills → **Install skills…** → folder `crates/core/resources/skills/frontend-assessment`. Use one route, not both: the store refuses a second skill with the same name.
2. **Link the skill to your agent for all projects.** Skills → `frontend-assessment` → **Use with agents…** → for example Claude Code → **all projects** (`~/.claude/skills`).
   - **Do not choose "this project" for the assessment repository.** That places a symlink inside the repository (`.claude/skills/…`), and it would end up in your submission if you commit everything.
   - Naurix has **not verified** that each agent loads a symlinked skill (shown as *Link only, not verified*). Check it tonight: start the agent in any folder and ask it to use the `frontend-assessment` skill. If it does not see it, copy the folder into the agent's skills folder by hand.
3. **Do not sync MCP servers into the assessment repository.** The Claude Code sync writes the project's `.mcp.json`. If you need an MCP server (for example Playwright), sync it into a different project or configure it for your user.
4. **Rehearse on any small repository.** Go through section 2 once so the clicks are familiar.

## 2. At the start of the assessment (about 5 minutes)

1. Clone or open the repository. In Naurix, **add its folder as a workspace**. A workspace is the project: every tab and agent session in it shares its memory notes.
2. Open **Git** and check the status loads. If Naurix reports the repository as blocked (it defines filters or includes in its local config, ADR 0017 §3), read the reason before you choose to trust it.
3. Open **Memory** and **turn memory on** for this workspace. It is off by default.
4. Launch your agent (⇧⌘A) in the workspace and tell it: *"Use the frontend-assessment skill. The task is in README.md (or paste the task). Start with Stage 1."*

## 3. The workflow "Frontend Developer Assessment — 180 Minutes"

Create it once per workspace (workflows belong to a workspace). Workflows → **New workflow**:

- Name: `Frontend Developer Assessment — 180 Minutes`
- Seven steps, each depending on the previous one (the editor offers earlier steps as dependencies):

| # | Step name | Agent | Time budget | Done when |
|---|---|---|---|---|
| 1 | Repository Discovery | your agent | 0:00–0:15 | Stage 1 snapshot saved as a note |
| 2 | Requirement Analysis | your agent | 0:15–0:30 | Requirements and acceptance criteria saved |
| 3 | Implementation Planning | your agent | 0:30–0:40 | You accepted the plan |
| 4 | Implementation | your agent | 0:40–2:20 | Every planned task committed |
| 5 | Testing and Validation | your agent, or a test custom agent (below) | 2:20–2:40 | Every check run and reported |
| 6 | Code Review | your agent | 2:40–2:50 | Review findings fixed or listed |
| 7 | Finalization | your agent | 2:50–3:00 | Clean `git status`, final checks run |

**Run** shows one review with every step's exact command. Approve it once for this run. Then:

- Each step starts **its own agent session** when the previous one is done. Open it with **Open terminal**.
- An interactive agent does not exit by itself. Press **Mark done** to finish the step. The agent keeps running, so you can go back to it.
- **Skip** goes on without a step. **Cancel run** stops tracking; running sessions are left alone.
- **Status and progress** are shown per step in the list or graph view. **History** keeps every run, even after the workflow is deleted.
- **Failure:** a step whose process exits non-zero is `failed`, and the steps after it show as blocked.
- **Retry:** start a new run. There is no per-step retry, no pause and no resume (ADR 0030 §5). Runs do not survive an app restart (they are marked `interrupted`).

**Passing results between stages.** A step carries no prompt and no output (ADR 0030 §4). The skill ends every stage with a **Context Snapshot**. Save it as a memory note, and when the next step's session opens, insert that note into it (section 4).

**Optional: real test evidence in step 5.** After Stage 1 you know the repository's test command. Add a custom agent (Agents → *Add custom agent…*) with that executable and its arguments, one per line (for example executable `pnpm`, argument `test`). Use it as step 5. Then the step succeeds only when the test command exits 0. Edit the workflow before starting the run, because a workflow cannot be edited while a run is active.

**Single-session alternative.** If you prefer one continuous agent conversation, skip the workflow and work through the skill's stages in that one session. Save the snapshots anyway: they protect you if the session ends.

## 4. Shared project context between sessions and tabs

- **What is shared:** only memory notes you saved in this workspace. Each agent session keeps its own conversation, and nothing is captured from terminals.
- **How:**
  1. At the end of a stage, copy the agent's Context Snapshot (overview, stack, commands, important files, requirements and acceptance criteria, decisions, progress, test results).
  2. Memory → new note, title `Assessment — Stage <n>`, paste, save.
  3. In another agent tab of the same workspace, make that pane active, then use **Insert into agent terminal** on the note. It is typed into the agent's input without Enter. Read it, then press Enter yourself.
- **Limits:**
  - At most 8,000 characters per note (the skill keeps snapshots under 6,000) and 200 notes per workspace.
  - A note that looks like it contains a secret is refused, with no override.
  - A multi-line note is inserted only when the agent has bracketed paste enabled; otherwise the UI refuses and says why. This was not checked with the real Claude Code or Codex input, so try it tonight. If it is refused, copy the note text and paste it yourself.
  - Insert is refused into a plain shell tab.

## 5. Git and QA during the assessment

- **Naurix never stages, commits or rewrites history.** You or your agent commit in a terminal. The skill commits one planned task at a time and stages only that task's files.
- **Git view:** status (staged, unstaged, untracked, ahead/behind) and per-file diffs. It refreshes when the window regains focus, when a session ends, and on Refresh.
- **History:** there is no log view in Naurix. Use `git log --oneline` in a terminal tab.
- **Tests, lint, typecheck, build:** run the commands the repository defines (the skill finds them in Stage 1 and never guesses), in a terminal tab or as custom agents.
- **Playwright or Cypress:** use them only if the repository already has them. Naurix does not bundle a browser runner.
- **Submission:** the repository folder as is, including `.git`. Check `git status` is clean, or only shows files you chose to leave out, and that no `.claude/`, `.mcp.json` or `.env` file was added.

## 6. Verification record (2026-12-01, macOS 14, Intel Core i5 development machine)

Run on branch `dev` after adding the skill and tests:

| Check | Command | Result |
|---|---|---|
| Rust format | `cargo fmt --all -- --check` | passed |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| Rust tests | `cargo test --workspace` | 278 passed, 0 failed, 1 ignored |
| Typecheck | `pnpm typecheck` | passed |
| Frontend tests | `pnpm test` | 21 files, 131 tests passed |
| Production build | `pnpm build` | built; two warnings from dependencies (chunk size, a module directive in `react-compiler-runtime`), unchanged by this work |

Tests added for this playbook:

- `crates/core/tests/skills.rs`:
  - `builtin_skill_is_seeded_once_unlinked_and_not_readded_after_uninstall` (now covers both built-in skills)
  - `frontend_assessment_skill_has_metadata_and_no_risk_flags`
- `crates/core/tests/memory.rs`: `an_assessment_context_snapshot_is_accepted_searchable_and_stays_in_its_workspace`
- `crates/core/tests/git.rs`: `an_edit_commit_refresh_cycle_is_reported_and_only_the_users_commits_exist`

**Not verified:**

1. That Claude Code, Codex or OpenCode load the symlinked skill.
2. A multi-line memory insert into a real agent's input.
3. The workflow with a real agent CLI as each step (ADR 0030 tested it with `sh` commands).
4. The whole playbook end to end in the app. Nobody has done a full 180-minute rehearsal.

## 7. Limitations

- Workflow steps carry no prompt and no output. Context moves only through notes you save and insert.
- No per-step retry, no pause/resume, no timeouts. A restart marks a run `interrupted`.
- Each workflow step starts a fresh agent session.
- Agents cannot write memory notes. Only you can, in the Naurix UI.
- No Git commit, log or history-rewrite features. These are deliberate (ADR 0017).
- Test results are evidence only when a check's exit code is used (custom agent) or its output is read in the session. "Succeeded" after **Mark done** is your judgement.
- Verified on macOS only. Windows and Linux were not run (ADR 0021).
