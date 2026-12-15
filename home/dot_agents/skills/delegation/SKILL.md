---
name: delegation
description: >-
  Choose the model tier by difficulty and consequence, and do work through project commands and dedicated tools.
  Use when choosing an operation interface, starting subagents or workflows, waiting on CI, rewriting prose, or reaching for a shell.
---

# Delegation

Use a maintained CLI for every operation it supports.
Use a service API or dedicated connector when the CLI lacks the operation.
Reserve browser automation for a concrete capability unavailable through those interfaces, and explain the gap before using the user's interactive account.
Preserve authorization already given.
Let the user handle human login and account security controls that require an interactive session.
Don't borrow browser session cookies to authenticate a CLI.

An authentication or permission failure is a prerequisite to resolve through the supported CLI flow.
An access error leaves the CLI's capability unchanged.
Resolve the required CLI access or ask the user to complete the blocked step.
Continue independent CLI work while an user-managed credential input is pending.

Pick the tier by difficulty and consequence, not by task type.

Use the top tier, Opus in Claude Code, for implementation, refactoring, and conflict resolution that changes behavior.
Use that tier for design, specifications, proofs, adversarial verification, security-sensitive work, and work that's hard to reverse.

Use the cheapest capable tier, Sonnet in Claude Code, for prose fixes, CI waits, branch updates, merge trains, conflict resolution that preserves both sides, reruns, formatting, and decision-record refreshes.

Give the delegate the goal, the constraints, and the gate that proves completion.

Use project commands such as `just`, `xtask`, and `pr-workflow`, and the client's file tools.
Never write files through inline interpreters, heredocs, or throwaway scripts.
Agent write hooks lint each changed supported file immediately, and the Bash guard checks scripts before execution, so fix every reported finding before continuing.
When a needed command lacks an implementation, add it to the project.
For disk usage and cleanup, use `storage-scout scan` and `storage-scout clean`.
The shell hook refuses recursive size scans.
