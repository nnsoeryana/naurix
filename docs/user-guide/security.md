# Security

## 1. Overview

"Security" appears in two places:

| Place | Purpose |
|---|---|
| **Security** in the sidebar | Read and compare **SARIF security reports** |
| **Settings → Security** | Review and withdraw what you allowed; see where data is kept |

Agents can run commands, change files and use the network with your user account. Naurix helps you control **what it starts** and **what it writes**. It does **not** control what a running agent does.

### The boundary

```text
You approve -> Naurix starts a program -> the program runs as YOU
               (controlled by Naurix)     (not controlled by Naurix)
```

> **There is no sandbox.** Naurix has no settings for filesystem access, command permissions, tool permissions, network access, trusted folders or security policies. Configure those in the agent itself, or with operating system tools.

## 2. The Security menu: reports

Choose **Security** in the sidebar, or run **Security reports** from the command palette (**⌘K**). A project must be open.

The menu does not run scanners, does not fix anything and does not send anything to an agent.

### Teams

The first screen lists your custom agents by **Red team**, **Blue team** and **Purple team**. A role is only a label that you set in **Add custom agent…**. It changes nothing about how the agent runs. Instructions for a team can be installed as skills (see **Skills**).

### Create a report

Run a SARIF-capable scanner yourself, in a terminal, as a custom agent or as a workflow step, and let it write to a file in the project. Check your scanner's own documentation for its SARIF option. Many scanners exit with `1` when they find issues: set **Success exit codes in workflows** to `0, 1` so the workflow continues. Be aware that a real scanner error which also exits `1` then counts as success.

### Open a report

1. Click **Open report…**.
2. Choose a `.sarif` or `.json` file. The dialog starts in the project folder.
3. Filter with the severity boxes (**Critical**, **High**, **Medium**, **Low**, **Info**) or **Filter by rule, file or message**.
4. Click **Close** when done.

| Rule | Value |
|---|---|
| Format | SARIF 2.1.0 |
| File size | up to 20 MiB |
| Results read | 5,000; the rest are only counted |
| Rows drawn | 1,000; filter to narrow the list |
| Message length | 500 characters |
| Code snippets | never read |
| Paths outside the project | removed; the finding is shown without a location |
| Messages that look like secrets | hidden |

Severity comes from the report's `security-severity` score if present (9 or more Critical, 7 or more High, 4 or more Medium, above 0 Low, 0 Info). Otherwise `error` is High, `warning` or no level is Medium, `note` is Low, `none` is Info. This reader has been tested with hand-written reports, not with real scanner output.

### Compare two reports

1. Click **Compare two reports…**.
2. Choose the **baseline** (older) file, then the **current** (newer) file.
3. Read the groups **New**, **Still present** and **No longer reported**.

> **"No longer reported" does not mean fixed.** It only means the scanner stopped reporting it.

Reports and findings are **never stored**. They disappear when you leave the view or switch project. The files stay where your scanner wrote them. There is no triage state and no history.

## 3. Approvals

### What asks for approval

| Action | Choices |
|---|---|
| Start a preset agent | **Allow once**, **Allow in this workspace**, **Always allow this program** |
| Start a custom agent | **Allow once**, **Allow in this workspace** |
| Create a Git worktree for an agent | Once only |
| Remove a worktree | Once only |
| Run a workflow | **Approve this run once and start** |
| Run, test or sync an MCP server | Separate review in **MCP** |
| Install a skill or link it to an agent | Separate review in **Skills** |
| Run Git in a repository that defines its own commands | **Trust this repository…** |

Normal shells need no approval. Commands you type are run as typed.

### Review and decide

1. Click **Launch** in the agent list. If no approval matches, a review opens.
2. Read the exact command, extra environment and working directory.
3. Click one of the allow buttons, or **Don’t allow**.

If you reject, nothing starts and nothing is created.

An approval covers a **fingerprint**: agent, program path, arguments, extra environment and (for custom agents) success exit codes. If any of these changes, you are asked again. A pending review expires after 5 minutes. There is no "approve everything" choice.

> **Important limits**
>
> - The fingerprint does **not** include the program file's contents. A replaced or updated binary at the same path stays approved.
> - It does not include the MCP secrets Naurix adds as environment at launch.
> - Approving a start approves **only the start**. Actions the agent takes later are governed by the agent's own permission system.

### Which approvals persist

| Choice | Lasts |
|---|---|
| Once | One use |
| Workspace | Until revoked or the project is removed, also after restart |
| Always (preset only) | Every project, until revoked, also after restart |
| Workflow run | Until the run ends |

## 4. Settings → Security

Open **Settings** (**⌘,**), then **Security**.

| Item | What you can do |
|---|---|
| **Telemetry** | Information: none is built in |
| **Network** | Information: Naurix uses the network on request only |
| **Data folder** | See where Naurix keeps its data |
| **Credential store** | See where MCP secrets are kept |
| **MCP approvals** | **Withdraw all…** |
| **Agent launch approvals** | **Revoke** one, **Revoke all**, view recent history |
| **Worktrees left behind** | **Remove…** worktrees of removed projects (branches are kept) |
| **Trusted Git repositories** | **Revoke** trust |

Revoking affects future starts. It does not stop a program that is already running.

Related settings elsewhere:

| Setting | Place |
|---|---|
| **Agents running at once** (1 to 16, default 4) | **Settings → AI Agents** (a resource limit, not a security control) |
| **Claude Code: show what it is doing** (off by default) | **Settings → AI Agents** |
| **Ask before closing running work** | **Settings → General** |

The status option adds hooks to that one launch. They report fixed words such as "waiting for approval", do not read prompts or answers, and do not change your Claude Code settings. It is verified for Claude Code only. A missing "waiting" status never means the agent is safe or idle.

## 5. Secrets and other protections

- **MCP secrets:** declare a name, write `${secret:NAME}` in the server definition, then use **Set value…**. The value is stored in the OS credential store (macOS Keychain, Linux Secret Service, Windows Credential Manager), not in Naurix's database or the agent's config file.
- Naurix passes those secrets as environment variables to Claude Code and OpenCode when it launches them. This includes the secrets of **every** enabled and approved MCP server. The agent process and the programs it starts can read them.
- **Custom agent environment values are stored unencrypted.** Secret-looking names and values are refused, but the check is not a guarantee.
- **MCP config sync** (Claude Code project `.mcp.json`, OpenCode global config) shows a preview, makes a backup and offers undo.
- **Skills** are untrusted. Naurix never runs their scripts, but an agent may.
- **Git view** is read-only. Naurix disables repository-defined helpers where it can, and refuses to run Git until you trust repositories where it cannot.
- **Worktrees** keep an agent's changes on a separate branch. A worktree is **not** a security boundary.

## 6. What is stored

| Stored in the app data folder | Not stored by Naurix |
|---|---|
| Project names and paths, session titles and states, settings, custom agent definitions (including environment values), MCP and skill definitions, approvals, worktrees, workflows and run history, memory notes you save | Terminal input and output, prompts, source code, report findings, MCP secret values |

Recent terminal output is kept **in memory only**, so a reloaded window can show it again. Your shell and agents keep their own history and logs, which Naurix does not control.

> Newer builds may add opt-in token usage tracking, which reads an agent's session log and keeps token counts. It is not covered by this table.

## 7. Best practices

### Using Naurix controls

- Prefer **Allow once** for anything unfamiliar. Use **Always allow this program** only for tools you trust.
- Read the whole command in every review, especially when the executable is `sh`, `bash`, `npx` or similar.
- Revoke old approvals regularly.
- Use a separate worktree when several agents work on one project.
- Approve only MCP servers you need, and read skill warnings before installing.
- Trust a Git repository only if you know where it came from.

### General developer practices (not enforced by Naurix)

- Give agents the least access they need, using the agent's own permission mode.
- Keep credentials out of project folders and notes; keep `.env` files out of agent reach where you can.
- Use short-lived, limited-scope tokens.
- Run untrusted code or agents in a virtual machine, container or separate user account.
- Review diffs before committing or pushing.
- Treat repository files, tool output and reports as untrusted: they can contain instructions aimed at an agent.

## 8. What Naurix does not protect

| Area | Depends on |
|---|---|
| Files an agent can read, change or delete | Operating system permissions and the agent |
| Network connections made by agents or commands | Your OS, firewall and the agent |
| Commands an agent runs after launch | The agent's own permission system |
| Data sent to AI providers | The agent and provider |
| Environment inherited from Naurix, shell profile contents | Your configuration |
| Custom agents, MCP servers, skills, scanners | The third party that wrote them |

macOS may ask whether **Naurix** may access Downloads, Documents or Desktop, because shells and agents are its child processes. **Don't Allow** denies access to that folder.

The app is not signed or notarized. Report vulnerabilities privately as described in the repository's `SECURITY.md`.
