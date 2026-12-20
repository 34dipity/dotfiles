---
date: 2026-12-21
status: proposed
---
# Register the Codex line ending hook with chezmoi

## Context

The [line ending decision](0017-lf-line-endings-everywhere.md) assigns registration to the adapter installer.
The resulting Codex command fails when the launching process lacks `~/.local/bin` on `PATH`.

## Decision

Let the [Codex template](../../home/dot_codex/modify_hooks.json) register the hook with the absolute runtime path for each profile.
Use [the existing file](https://www.chezmoi.io/reference/target-types/) to replace managed registrations and keep unrelated handlers.
Keep the adapter installer responsible for Claude Code.

## Alternatives

The installer could generate absolute paths too.
It would have to reproduce the template's quoting and Windows command selection.

## Consequences

Codex requires [review of the changed hook](https://learn.chatgpt.com/docs/hooks#review-and-trust-hooks).
The conversion rules stay the same.
Revisit registration if Codex changes how it loads user hooks.

## Confirmation

Apply each profile twice and check that one managed handler remains.
Run the handler with a minimal `PATH` and verify that it converts modified text to LF.
