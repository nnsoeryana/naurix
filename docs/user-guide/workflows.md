# Workflows

## 1. Overview

A **workflow** is a saved list of **steps**. Each step starts one agent. A step can wait for earlier steps. A **run** is one execution of a workflow.

| Normal agent session | Workflow |
|---|---|
| You start one agent by hand | Several agents start in your saved order |
| Opens in its own tab | Steps start hidden; you open their terminal when you want |
| Reviewed per launch (unless already approved) | One review for the whole run |

Use a workflow when you repeat the same order of programs, for example build, test, lint, then an agent review.

**What a workflow cannot do:** no stored prompts, no automatic input to agents, no passing output from one step to another, no conditions, loops, retries, timeouts, schedules or variables. Workflows belong to one project. There are no folders, templates, duplicate, import or export functions.

## 2. Open the Workflows menu

1. Open a project.
2. Choose **Workflows** in the sidebar. There is no keyboard shortcut or command palette entry for this menu.

The view shows your saved workflows, then **Runs**.

## 3. Create a workflow

1. Click **New workflow**.
2. Type a name (1 to 60 characters).
3. For step 1, edit the step name and choose the agent.
4. Click **Add step** for each further step.
5. Under **Starts after:**, tick the earlier steps this step must wait for. With nothing ticked, it starts when the run starts.
6. Use **Remove** to delete a step.
7. Click **Save**.

Only earlier steps can be ticked, so you cannot create a loop. Put steps in the right order when you add them: there is no control to reorder them.

| Limit | Value |
|---|---|
| Steps per workflow | 1 to 24 |
| Dependencies per workflow | 64 |
| Workflow and step names | 1 to 60 characters |

## 4. Prepare the agents for your steps

A step has no settings of its own except its name, agent and dependencies. To give a program fixed arguments, create a **custom agent**: press **⇧⌘A**, then **Add custom agent…**.

| Field | Rule |
|---|---|
| **Name** | 1 to 60 characters |
| **Executable (command name or absolute path)** | for example `npm` or `/usr/local/bin/semgrep` |
| **Arguments (one per line, no shell quoting needed)** | up to 64; credentials are refused |
| **Environment (NAME=value per line)** | up to 32; stored **unencrypted**; secret-looking names and values, `LD_*` and `DYLD_*` are refused |
| **Security role (a label only)** | None, Red team, Blue team, Purple team |
| **Success exit codes in workflows** | up to 8 numbers from 0 to 255; default `0` |

Arguments are passed directly to the program, not through a shell. Pipes, `&&` and `>` do not work unless the executable is a shell, for example executable `sh` with arguments `-c` and `npm run build && npm test` on two lines. Review such agents with care.

## 5. Edit and delete

- **Edit** opens the editor. **Delete** removes the workflow **immediately, without asking for confirmation**.
- Both buttons are disabled while that workflow has a running run.
- Deleting a workflow keeps its past runs.

## 6. Run a workflow

1. Click **Run**. Nothing starts yet.
2. Read the review **Run “name”?**. It shows each step, the exact program, arguments and extra environment, which steps it waits for, and any success exit codes.
3. Click **Approve this run once and start**, or **Cancel**.

If a step's agent is missing, you get an error such as `Step 2 (test): that agent is not installed or no longer exists.` and nothing starts. A review is valid for 5 minutes. Only one run of the same workflow can be active.

**How steps run**

- A step starts when every step it waits for is `succeeded` or `skipped`.
- Independent steps run at the same time.
- Running steps count against **Agents running at once** (**Settings → AI Agents**, default 4, range 1 to 16). A step with no free slot waits and starts later.
- Steps run in the project folder. Worktrees are not available for workflow steps, so two steps running together can overwrite each other's files.
- Steps start in a hidden terminal. Naurix types nothing into them.

## 7. Monitor progress

Choose **Graph** (default) or **List** above the runs. Both show the same information.

| Label | Meaning |
|---|---|
| `Waiting` | Waiting for earlier steps or a free agent slot |
| `Running` | The program is running |
| `Succeeded (exit 0)` | The program exited with code 0 |
| `Marked done` | You clicked **Mark done** |
| `Failed: …` | Error exit, launch problem or signal. Reasons: `exited with an error`, `agent not found`, `approval missing`, `could not start`, `interrupted` |
| `Blocked: a step before it did not succeed` | It will not start by itself |
| `Skipped` | You clicked **Skip** |
| `Cancelled` | The run was cancelled |

> **Known quirk:** a step that succeeds with a non-zero success code (for example `1`) is labelled `Marked done`, although you did not click anything.

Run states are `running`, `succeeded`, `failed`, `cancelled` and `interrupted`. A succeeded step only means the program ended cleanly (or you said so). It does not mean the result is correct.

### Buttons during a run

| Button | Effect |
|---|---|
| **Open terminal** | Attaches the running step to a terminal tab, so you can read and type |
| **Mark done** | Finishes the step for the workflow. **The program keeps running.** |
| **Skip** | Skips a step that has not started, so later steps can continue |
| **Cancel run** | Starts nothing new. **Running programs are left open.** |

> **Warning: open the terminal first.** **Open terminal** is offered only while a step is running. After the step ends, or after **Mark done** or **Cancel run**, the button is gone. If you never opened that terminal, you cannot read its output from the Workflows view, and a program that is still running stays hidden: it is not listed under **Agents**, still uses an agent slot, and stops only when it exits or you quit Naurix. For commands whose output you need, write the output to a file.

## 8. Run history

The **Runs** section lists the latest 20 runs of the project, with state, start time, step states and exit codes. Output, prompts and commands are not stored. There is no button to delete a single run; removing the project deletes its runs.

## 9. Failed or interrupted runs

- **A step failed:** steps that depend on it show as blocked. When nothing else is running or able to start, the run ends as `failed` and no step can be skipped any more. While other steps are still running, you can click **Skip** on a blocked step so that the steps after it may continue. There is no retry: fix the cause and start a new run.
- **Skipping a failed step is not possible.** **Skip** applies only to steps that have not started.
- **The app was quit or restarted:** the run is marked `interrupted` and is not resumed. Start a new run.

## 10. Approval and permissions

| Action | Approval |
|---|---|
| Start a run | Once, covering the listed steps |
| Each step during the run | Covered by the run; no further question |
| Create a Git worktree | Not part of workflows |
| What the agent does after it started | **Not controlled by Naurix** |

The run permission ends when the run ends. You can see it under **Settings → Security → Agent launch approvals** as **This workflow run only** and **Revoke** it to stop further steps from starting (they fail with `approval missing`). A step whose agent also has a standing approval (**Allow in this workspace** or **Always allow this program**) can still start.

If an agent's program path or arguments change after you approved the run, that step fails with `approval missing`.

To reject a run, click **Cancel** in the review.

## 11. Examples

All examples use only the features above. Create the custom agents first. Adapt the commands to your project.

### Code review

1. Custom agent `Diff`: executable `git`, argument lines `diff`, `--stat`.
2. Workflow `Review`: step `changes` (Diff), step `review` (Claude Code or another agent), **Starts after:** `changes`.
3. Run and approve. Click **Open terminal** on `review`, type your review request, then **Mark done**.

The agent does not receive the output of `changes`. Ask it to look at the diff itself.

### Feature development

1. `plan` (agent) → `implement` (agent) → `test` (custom agent for your test command).
2. In `plan`, ask the agent to write its plan to a file. **Open terminal** first, **Mark done** when the file is written.
3. In `implement`, tell the agent to read that file. Files are the only way to hand work from one step to the next.

### Bug investigation

1. `reproduce` (custom agent running the failing test) and `investigate` (agent) with **no** dependency between them, so both start together. A failing test would otherwise block the next step.
2. Open both terminals.

### Documentation

1. `build` (your build command) → `write-docs` (agent). Type the documentation request yourself.

### Several agents

Add two review steps with different agents, both waiting for `build`. They run in parallel in the same folder, so ask them to report only, or to write to different files.
