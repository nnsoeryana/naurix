# Troubleshooting

## Workflows

| Problem | Likely cause | Diagnose and fix |
|---|---|---|
| **New workflow** is disabled | A draft is already open, or the agent list is empty | Save or cancel the draft. Open the agent launcher once, then return |
| **Run**, **Edit**, **Delete** disabled | A run of this workflow is active, or a review is open (**Run**) | Finish or **Cancel run**; close the review |
| `that agent is not installed or no longer exists` | Program not found, or custom agent deleted | Check the path in **Settings → AI Agents**, or edit the step |
| `This approval request is no longer valid` | Review older than 5 minutes | Click **Run** again |
| Step stays `Waiting` | Earlier step not finished, or no free agent slot | Check the earlier steps; close agents or raise **Agents running at once** |
| Step stays `Running` forever | Interactive agents do not exit by themselves | **Open terminal**, work, then **Mark done** |
| `Failed: exited with an error` | Non-zero exit code | Run the same command in a terminal to see the output |
| `Failed: approval missing` | Command changed after review, or approval revoked | Start a new run and review it |
| `Failed: could not start` | For example, the project folder is gone | Check the folder exists |
| `Blocked` | A required step failed or was cancelled | Start a new run. While the run is still `running`, you can **Skip** the blocked step if safe |
| Scanner step fails although it worked | It exits non-zero when it finds issues | Set **Success exit codes in workflows** |
| Step with success code 1 shows `Marked done` | Known labelling quirk | It succeeded |
| Run is `interrupted` | Naurix was restarted | Start a new run |
| A hidden program is still running | You used **Mark done** or **Cancel run** without opening its terminal | Quit Naurix (this stops all processes) |
| A command with `&&` or `\|` fails | Arguments are not run through a shell | Use executable `sh` with arguments `-c` and the command |

## Memory

| Problem | Likely cause | Fix |
|---|---|---|
| Only a checkbox is visible | Memory is off for this project | Tick **Use memory in this project** |
| Notes disappeared | Memory was turned off, or another project is selected | Turn it on; check the project name next to the title |
| `Line N looks like …` | Secret check matched | Remove or rewrite that line |
| `A project can hold at most 200 notes` | Limit reached | Delete or merge notes |
| `No notes match.` | Search matches word beginnings only, all words | Use fewer or shorter words |
| `Open an agent first: there is no active terminal.` | No active pane | Open an agent, click its pane, try again |
| `The active terminal is not an agent…` | A shell pane is active | Click the agent's pane first |
| `The active agent is not running.` | The agent exited | Restart it |
| `This agent does not accept multi-line paste safely…` | The program did not enable bracketed paste | Copy the text yourself, or put one short line in the title with empty text |
| Export buttons disabled | No notes, or Memory off | Add a note or turn Memory on |
| `Nothing was written.` | Dialog cancelled | Export again |
| `Could not write the file` | No write permission or bad location | Choose another folder |

## Security

| Problem | Likely cause | Fix |
|---|---|---|
| `Open a project to read security reports.` | No project selected | Select one |
| Report refused | Not JSON, not SARIF 2.1.0, or over 20 MiB | Check the scanner's output format; split large reports |
| Findings without a location | Path outside the project | Run the scanner from the project folder |
| `Message hidden` | Message looked like it held a secret | Read the original file carefully, and rotate the secret if it is real |
| Everything shows as **New** in a comparison | Different tools, rules, paths or messages | Compare reports from the same scanner, version and folder |
| Team shows `no agent yet` | No custom agent has that role | Edit a custom agent and set **Security role** |
| Asked to approve again | Program path, arguments or environment changed, or approval revoked | Review and approve if the change is expected |
| Agent starts without asking | A standing approval exists | **Settings → Security → Agent launch approvals → Revoke** |
| `This repository runs commands from its own configuration` | Repository defines filters or includes | **Trust this repository…** only if you know it |

## General

| Problem | Fix |
|---|---|
| Agent shows **Not found** | **Set up…** and choose the executable |
| `cargo: command not found` | `source ~/.cargo/env` or open a new terminal |
| `Port 1420 is already in use` | Another development instance is running; stop it |
| "App is damaged" on another Mac | Unsigned app: right-click → **Open** |

When you report a bug, include the version and architecture from **Settings → General**. Do not paste secrets or private terminal output.
