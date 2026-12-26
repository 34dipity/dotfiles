---
status: proposed
date: 2026-10-23
---
# Resolve SSH agents at use time

## Context

Stale session sockets break long-running clients.
Git signing must keep its [independent password manager](sign-through-the-password-manager-agent.md).

## Decision

Resolve authentication for each connection through [OpenSSH configuration](https://man.openbsd.org/ssh_config.5).
The [routing rules](https://github.com/34dipity/dotfiles/blob/953a7ee94f5c5264b89892f4ab4af01428a7eadc/crates/rules/src/herdr_rules.rs) select Herdr only when all keys are present.
Otherwise, select 1Password.
Preserve forwarded agents, explicit socket overrides, and existing host configuration.
A [locked supervisor](https://github.com/34dipity/dotfiles/blob/953a7ee94f5c5264b89892f4ab4af01428a7eadc/crates/dotguard/src/bin/herdr-agent/unix.rs) requires approval to reload keys after eight hours.
[Health checks](https://github.com/34dipity/dotfiles/blob/953a7ee94f5c5264b89892f4ab4af01428a7eadc/crates/dotfiles/src/herdr.rs) report stale Codex environments.
The [launcher](https://github.com/34dipity/dotfiles/blob/953a7ee94f5c5264b89892f4ab4af01428a7eadc/crates/dotguard/src/herdr.rs) refuses duplicate servers.
Cleanup requires exact PID confirmation, an identity recheck, and SIGTERM.

## Alternatives

Session caches keep stale selections.
A protocol proxy adds another persistent boundary.
Automatic termination risks active work.

## Consequences

Mac and Linux resolve routing at use time.
Windows and WSL keep their existing bridge.
Approval, process observations, and service availability remain external boundaries.
Retire legacy agents after review.

## Confirmation

[Tests](https://github.com/34dipity/dotfiles/blob/953a7ee94f5c5264b89892f4ab4af01428a7eadc/crates/dotguard/tests/herdr_agent.rs) and [proof obligations](../../policy/obligations.toml) check routing and lifecycle decisions.
Reconsider if signing isolation fails.
