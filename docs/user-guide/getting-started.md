# Getting started

## 1. Install and run

Naurix is built from source. There is no signed installer.

| Requirement | macOS command |
|---|---|
| Compiler tools | `xcode-select --install` |
| Rust | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Node 22 or newer | `brew install node` |
| pnpm | `npm install -g pnpm` |

From the Naurix source folder:

```sh
./run.sh doctor     # check the requirements
./run.sh            # run in development mode
./run.sh app        # or build Naurix.app and open it
./run.sh sandbox    # or run a second copy with throwaway data, for experiments
```

## 2. Open a project

1. Click **Open project folder…** (or press **⌘O**) and choose a folder. The folder becomes a *project* (also called a *workspace* in some labels).
2. Click **New terminal** (**⌘T**) for a normal shell.
3. Press **⇧⌘A** to open **Launch an AI agent**.

On Linux and Windows, use **Ctrl+Shift+O**, **Ctrl+Shift+T** and **Ctrl+Shift+A**.

## 3. Set up your agents

Built-in presets: Claude Code (`claude`), OpenAI Codex CLI (`codex`), Gemini CLI (`gemini`), Antigravity CLI (`agy`) and OpenCode (`opencode`). Naurix never installs them. A preset is a plain terminal launch; extra features depend on what has been verified for each agent (see **What Naurix can do with this agent** in the launch review).

- If an agent shows **Not found**, click **Set up…** and choose its executable.
- To add any other command, click **Add custom agent…**. A custom agent can also be a plain command such as `npm test`. See [Workflows](workflows.md#4-prepare-the-agents-for-your-steps).

> Google stopped Gemini CLI for most individual accounts on 18 June 2026. Naurix shows a notice and also offers Antigravity CLI.

## 4. A first tour (about 10 minutes)

This tour uses a harmless command, so you need no AI account.

1. **Create two custom agents.** Open the launcher (**⇧⌘A**), click **Add custom agent…** and save:

    - Name `Check status`, Executable `git`, Arguments (one per line) `status`.
    - Name `List files`, Executable `ls`, Arguments `-la`.

2. **Try Workflows.** Choose **Workflows** in the sidebar, click **New workflow**, name it `Tour`. Set step 1 to `Check status`. Click **Add step**, set step 2 to `List files` and tick step 1 under **Starts after:**. Click **Save**.
3. Click **Run**, read the commands, then click **Approve this run once and start**. Both steps should show `Succeeded (exit 0)` (`git status` needs the project to be a Git repository).
4. **Try Memory.** Choose **Memory**, tick **Use memory in this project**, click **New note**, add a title and a short text, click **Save**.
5. **Check Security.** Open **Settings**, then **Security**, and look at **Agent launch approvals**.
6. **Security reports.** Choose **Security** in the sidebar. If you have a `.sarif` file from a scanner, click **Open report…**.

## 5. How the three menus work together

| Menu | Answers | Does not do |
|---|---|---|
| Workflows | "Run these programs in this order" | Send prompts, pass data between steps |
| Memory | "Remember what I wrote about this project" | Collect anything by itself |
| Security | "Show me what a scanner reported" | Run scanners, change permissions |

Permissions are **not** configured in the Security menu. Approvals appear when something is about to start, and you manage them under **Settings → Security**.

## 6. Recommended developer routines

### Routine A: start of a work session

1. Select your project in the sidebar.
2. Open **Memory** and read your notes (architecture, conventions, current task).
3. Open **Settings → Security** and revoke approvals you no longer want.
4. Launch an agent. For work that must not touch your files directly, tick **Run in a separate worktree**.
5. In **Memory**, click **Insert into agent terminal** on a relevant note, check the text, then press Enter yourself.

### Routine B: build, test, then review

1. Add custom agents for your build and test commands.
2. Create a workflow: `build` → `test` → your AI agent as `review`.
3. Run it. When `review` starts, click **Open terminal**, type your instructions (or insert a memory note first), and work with the agent.
4. When you are satisfied, click **Mark done**. The agent keeps running until you close it.

### Routine C: security scan and regression check

1. Add your scanner as a custom agent that writes SARIF to a file in the project. If it exits with `1` when it finds issues, set **Success exit codes in workflows** to `0, 1`.
2. Run it alone or as a workflow step. Keep the report, for example as `reports/before.sarif`.
3. Ask an agent to fix the findings (you type the request).
4. Run the scanner again, writing `reports/after.sarif`.
5. Open **Security**, click **Compare two reports…**, choose the older file, then the newer one.

### Routine D: end of a work session

1. Write down decisions and open tasks as a note in **Memory**. Several agents in the same project can use the same note, because you insert it yourself.
2. Close agents you do not need. Quitting Naurix stops every process.
