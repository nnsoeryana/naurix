# FAQ

## General

**Do I need Workflows or Memory to use Naurix?**
No. It works as a normal terminal without them.

**Does Naurix send my code or prompts anywhere?**
Naurix has no telemetry and does not call AI services. The agents you run talk to their own providers.

**Do I need an account?**
Naurix needs none. Your agents may.

**Do sessions survive closing the window?**
On macOS, closing the window hides it and processes keep running. Quitting stops them. After a restart, old sessions are shown as interrupted.

**Does Naurix track token usage?**
Not in the version this manual describes. An opt-in usage tracking feature is being developed and is not covered here.

## Workflows

**Can a workflow send a prompt to an agent?** No. You type it yourself.

**Can one step use the output of another?** Not directly. Use files.

**Can I schedule or retry a workflow?** No.

**Can I share a workflow with another project or person?** No export or copy function exists.

**How does Naurix know a step is finished?** The program exits, or you click **Mark done**. It never reads the output to guess.

**Does Cancel run kill the agents?** No.

## Memory

**Does Naurix learn from my sessions?** No. Only you create notes.

**Can an agent read my notes by itself?** Naurix offers no tool or file for that. Note that an agent runs as your user, and the database is not encrypted.

**Is there global memory?** No. Notes belong to one project.

**Can Naurix scan my repository?** No.

**Are notes committed to Git?** No. Only an export you choose can place them in a repository, after a warning.

**Can I import notes?** No.

## Security

**Does the Security menu scan my project?** No. It reads reports you choose.

**Can I restrict what an agent can read or run?** Not in Naurix. Use the agent's permission settings or operating system isolation.

**Is there an "approve everything" option?** No.

**Can Naurix approve an agent's tool request for me?** No. You answer in the agent's terminal.

**Are findings saved?** No.

**Is a worktree a sandbox?** No. It separates changes, not access.

**Are Red, Blue and Purple teams separate programs?** No. They are labels on custom agents.
