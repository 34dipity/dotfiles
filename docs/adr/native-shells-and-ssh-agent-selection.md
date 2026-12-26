---
status: proposed
date: 2026-12-26
---
# Use native shells and resolve SSH agents without Herdr

## Context

The [desktop profiles](https://github.com/34dipity/dotfiles/issues/906) no longer need Ghostty, Herdr, or Zed.
The [earlier SSH design](resolve-ssh-agents-at-use-time.md) depends on a dedicated agent even to select another socket.

## Decision

Keep Rex on macOS, Kitty with Nushell on Linux, and [Alacritty](alacritty-for-windows-terminal.md) with PowerShell on Windows.
Use the configured editor fallback when Visual Studio Code is unavailable.
Remove the dedicated Herdr agent and its launchers.

On macOS and Linux, use [OpenSSH configuration](https://man.openbsd.org/ssh_config.5#IdentityAgent) to select an explicit socket first, then the inherited agent for SSH sessions.
Local connections otherwise use 1Password.
Preserve host includes and [independent Git signing](sign-through-the-password-manager-agent.md).

## Alternatives

Keeping the selector would preserve a redundant executable and its lifetime checks.
A fixed socket would break forwarded sessions.

## Consequences

Users lose Herdr session restoration and its separate key cache.
SSH evaluates the socket tests on each connection.
Windows and WSL keep their existing SSH configuration.
Reconsider the selector if a supported shell can't run the socket tests.

## Confirmation

Check the rendered profiles for obsolete packages, services, and launchers.
Test the editor fallback and compare agent selections with `ssh -G`.
Verify that removing managed files preserves unrelated files.
