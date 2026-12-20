---
date: 2026-12-21
status: accepted
---
# Remove the spoken development notifications

## Context

Speech assumed a person waiting beside the agent.
Agents now finish longer work alone, and client apps show their own notifications.
Every commit, push, and Claude Code tool call still started an extra process.

## Decision

Remove the [speech](speak-fixed-development-events-through-an-optional-desktop-queue.md), its [warnings](report-optional-notification-failures-with-fixed-warnings.md), and its [Git companion route](isolate-spoken-git-in-the-matching-companion.md).
Commit and push run in the Git frontend again, while the companion keeps signing and Renovate.
Applying a profile removes the installed files and handlers, and cuts only the retired link from a Codex `notify` chain.

## Alternatives

Frequency `off` by default keeps every process, rule, and proof for a silent feature.
Deleting only the sources leaves handlers that call a missing command.

## Consequences

The client's own notification is the one signal.
The cleanup stays in the templates until every host has applied it.
Reconsider if a client without notifications becomes a main tool.

## Confirmation

The [settings tests](../../xtask/tests/agent_memory.rs) keep only foreign handlers on hosts with old ones.
The [wrapper tests](../../crates/dotguard/tests/git_wrapper.rs) commit and push without the companion.
