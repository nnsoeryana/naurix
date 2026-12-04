# Naurix User Manual

Naurix is an open-source, terminal-first desktop application for running normal shells and AI coding CLI agents side by side, per project. This manual explains three menus: **Workflows**, **Memory** and **Security**.

Naurix is not an AI model, a code editor or a cloud service. It starts the command line programs you already installed, and it asks you before it starts an agent. No account is needed, and Naurix has no telemetry.

This manual describes the code as of 4 December 2026 (branch `feat/usage-tracking`, commit `938ec75`). Token usage tracking was being added while this manual was written; it is **not covered**, and a newer build may show a **Usage** menu and extra settings. Text in **bold** is the exact label shown in the application.

## Documentation

| Page | What you find there |
|---|---|
| [Getting started](getting-started.md) | Install, open a project, a first tour of the three menus, combined developer routines |
| [Workflows](workflows.md) | Save and run a set of agents in a fixed order |
| [Memory](memory.md) | Keep project notes you write, and type them into an agent |
| [Security](security.md) | Read SARIF reports, approvals, permissions, limits of protection |
| [Troubleshooting](troubleshooting.md) | Problems, causes and fixes |
| [FAQ](faq.md) | Short answers |

## Recommended reading order

1. [Getting started](getting-started.md)
2. [Security](security.md), at least "What Naurix does not protect"
3. [Memory](memory.md)
4. [Workflows](workflows.md)
5. [Troubleshooting](troubleshooting.md) and [FAQ](faq.md) when needed

## Before you start

> **Maturity warning.** Naurix is in early development. The Workflows, Memory and Security screens have been tested by automated tests and scripts. According to the project's own records, they have not had a human visual review, the native file dialogs (memory export, report opening) have not been driven by tests, and workflows have only been run with plain shell commands, not with real AI agent CLIs.

**Platforms.** macOS is the platform the app is developed and run on (recorded runs are on an Intel Mac; Apple Silicon validation is still pending). Linux and Windows code exists but has not been validated on real hardware.

**Screenshots.** This manual has none. No screenshot of these three screens has been captured from the real application, and no mock-ups are used in their place.
