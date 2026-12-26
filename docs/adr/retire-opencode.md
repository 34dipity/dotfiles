---
status: proposed
date: 2026-12-26
---
# Retire OpenCode from the managed profiles

## Context

The [supported clients](https://github.com/34dipity/dotfiles/issues/904) are Claude Code and Codex.
OpenCode still needs plugins and a [GitHub token](github-mcp-uses-the-github-cli-login.md).

## Decision

Remove OpenCode, its launcher, and its dependencies.
Keep the native clients and their shared instructions.
Before backup and application, supply [chezmoi’s recorded hashes](https://www.chezmoi.io/reference/commands/state/) to the [removal template](https://www.chezmoi.io/reference/special-files/chezmoiremove/).
Remove only matching regular files.

## Alternatives

An optional profile would still need plugin checks and token handling.
Deletion by path risks personal files on fresh installations.

## Consequences

OpenCode loses access to the launcher’s token.
Direct chezmoi commands lack the supplied hashes and leave OpenCode files intact.
The profile command preserves edits, links, untracked files, credentials, and history.

## Confirmation

Render every profile and test both clients.
Check removal after installation and preservation of personal files at identical paths.
