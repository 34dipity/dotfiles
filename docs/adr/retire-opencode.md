---
status: proposed
date: 2026-12-26
---
# Retire OpenCode from the managed profiles

## Context

The [supported clients](https://github.com/34dipity/dotfiles/issues/904) are Claude Code and Codex.
OpenCode still needs a package, plugins, and a [launcher that reads the GitHub CLI token](github-mcp-uses-the-github-cli-login.md).

## Decision

Stop provisioning OpenCode and remove its integrations, dedicated dependencies, and checks.
Retire only the files that dotfiles managed.
Keep the shared instructions, native hooks, and secret selection for Claude Code and Codex.

## Alternatives

An optional profile would still need the SDK, plugin checks, and token handling.
No current profile needs OpenCode.

## Consequences

The agent launcher no longer offers OpenCode or forwards the GitHub token.
A profile update can remove local edits to managed files.
It leaves unrelated files, credentials, and conversation history in place.

## Confirmation

Render every profile and check its tools, shell commands, and paths.
Apply a profile over a previous configuration and verify that unrelated files survive.
Test the remaining clients and their hooks.
