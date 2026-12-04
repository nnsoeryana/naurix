# Memory

## 1. Overview

**Memory** is a set of notes **that you write** about a project. It keeps useful knowledge, such as architecture decisions or coding rules, so you can give it to any agent again without retyping it.

| | Memory note | Agent conversation history | Project file |
|---|---|---|---|
| Who writes it | You, in Naurix | The agent CLI | You or your tools |
| Where it lives | Naurix database on your computer | Managed by the agent, outside Naurix | Your project folder |
| Shared between agents | Yes, when you insert it | Normally no | Yes, if the agent reads it |
| In Git | No | Depends on the agent | If you commit it |

## 2. Types and scope

There is **one** kind: **project memory**. A note belongs to one project and is not visible in other projects.

| Concept | Status |
|---|---|
| Project memory | Available |
| Global memory (all projects) | Not available |
| Session memory | Not available |
| Separate knowledge types, tags, folders, attachments | Not available |

## 3. Project knowledge (scanning and indexing)

Naurix does **not** scan, index or analyze your project. It does not build an architecture map and does not refresh notes after code changes.

| Step | What happens in Naurix |
|---|---|
| Project indexing | Not available |
| Memory storage | Only the text you save |
| Giving context to an agent | Only when you click **Insert into agent terminal** |

To capture project knowledge, ask an agent to summarize the project, read the summary, then copy the parts you trust into a new note. Update that note yourself when the code changes.

## 4. Turn Memory on

Memory is **off** for every project at first.

1. Select the project.
2. Choose **Memory** in the sidebar.
3. Tick **Use memory in this project**.

If you untick it later, notes are **kept but hidden**. The view says how many are kept and offers **Delete all notes**.

## 5. Create, edit and delete notes

**Create**

1. Click **New note**.
2. Type a **Title** and the text.
3. Click **Save**. (**Cancel** discards it.)

**Edit:** click **Edit** on a note, change it, click **Save**.

**Delete one:** click **Delete** on the note. It is removed **immediately, without confirmation**.

**Delete all:** click **Delete all**, then confirm.

An unsaved note is lost if you switch project or leave the Memory view.

| Limit | Value |
|---|---|
| Title | 1 to 100 characters |
| Text | up to 8,000 characters |
| Notes per project | 200 |
| Search results | 50 |

### Secrets are refused

Before saving, Naurix looks for private keys, AWS access keys, GitHub tokens, `sk-…` API keys, Slack tokens, Google API keys, JSON web tokens, and lines like `password = <long random value>` (also `secret`, `token`, `api_key`, `private_key` and similar). A match blocks the save and names the line and the kind, never the value. There is no "save anyway".

> **Warning:** this check is a safety net, not a guarantee. It can miss secrets (for example a password of plain words, or a short one) and it can refuse harmless text. Never put secrets in notes.

## 6. Find and organize

- **Search notes** matches the start of words (`depl` finds "deploy"). All words you type must match. Up to 8 words are used. Results are ordered by relevance.
- With an empty search box, notes are listed with the most recently updated first.
- There are no tags or folders. Use title prefixes to organize, for example `arch:`, `style:`, `task:`.

## 7. Give a note to an agent

You control what an agent receives: nothing is sent unless you insert a specific note.

1. In a terminal tab, make the **agent's pane the active pane**. The agent must be running.
2. Open **Memory**.
3. Click **Insert into agent terminal** on the note.
4. Naurix switches to the terminal and pastes the **title and text** into the agent's input. **Enter is not pressed.**
5. Read it, edit if needed, then press Enter yourself.

Rules:

- A plain shell is refused, because pasted line breaks could run commands.
- A note with a title **and** text is multi-line. It is inserted only if the agent accepts safe multi-line paste (*bracketed paste*). Otherwise Naurix refuses. Only a title-only note is a single line.
- Behavior with real Claude Code or Codex input fields has not been recorded as tested. Always check what appears before pressing Enter.
- After you press Enter, the text is handled by the agent and may be sent to its AI provider.

Naurix does not write `CLAUDE.md`, `AGENTS.md` or any other agent file, and agents have no way to create or read notes by themselves.

## 8. Export

1. Click **Export Markdown** or **Export JSON** (enabled when there is at least one note and Memory is on).
2. Choose a location in the save dialog.
3. If the location is inside a Git repository, a second warning appears. Choose **Write here** or **Cancel**.

The export holds all notes with the project name and dates. There is **no import**.

## 9. Privacy and data control

| Question | Answer |
|---|---|
| What is stored? | Titles, text and dates of notes you save, plus a search index |
| What is not captured? | Prompts, agent answers, terminal output, files |
| Is anything created automatically? | No |
| Where? | The SQLite database `naurix.db` in the app data folder. On macOS: `~/Library/Application Support/dev.naurix.app/naurix.db` |
| Encrypted? | **No.** Naurix does not encrypt notes. Anyone who can read your user files can read them |
| Synced to a cloud? | Not by Naurix. Your own backup or sync tools may copy the file |
| Removal | **Delete**, **Delete all**, or removing the project. This removes the note from the app and its search index; secure erasure from disk is not guaranteed |

To see the exact data folder, open **Settings → Security → Data folder**.

## 10. Examples

### Save architecture knowledge

Title: `arch: overview`

```text
UI: React in src/. Core logic: Rust in crates/core. src-tauri is only a bridge.
Rule: no business logic in the UI or in command handlers.
Decisions are recorded in docs/adr/.
```

### Save coding conventions

Title: `style: rules`

```text
- Run tests and lint before saying a task is done.
- Do not add a dependency without asking.
- Schema changes need a new migration; never edit an old one.
```

### Reuse context in a new session

1. Launch an agent.
2. Open **Memory**, search `arch`, click **Insert into agent terminal**.
3. Add your task after the pasted text and press Enter.

### Share knowledge between agents

1. Finish work with agent A and ask it for a short summary (decisions, progress, open points).
2. Copy the summary into a new note titled `task: login screen`, after checking it.
3. Activate agent B's pane and insert the note.

Each agent keeps its own conversation. Only what you saved and inserted is shared.
