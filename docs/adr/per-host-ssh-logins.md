---
date: 2026-11-03
status: accepted
---
# Give each generated SSH host its own login

## Context

[ADR 0020](0020-os-family-push-evidence.md) assumed one login for all hosts.
Windows needed a different account.
The managed SSH configuration omitted the generated hosts, so `hosts doctor` tried the wrong login.

## Decision

Amend [ADR 0020](0020-os-family-push-evidence.md) to give each peer its own `Host` and `User`.
`hosts sync` prefers `--user HOST=USER`, then `--user USER`, the saved login, and finally the hub remote.
Each alias inherits the login from a shared block.

On macOS and Linux, include `~/.local/state/hosts/ssh_config` immediately before the agent file in `~/.ssh/config`.
The agent file ends inside `Host *`.
The [guard](../../crates/rules/src/ssh_rules.rs) preserves host directives and enforces include order.
Windows keeps its unmanaged configuration.

## Alternatives

Manual aliases bypass generated logins and pinned keys.
Repeated prompts duplicate stored information.

## Consequences

Offline peers prevent key pinning over the tailnet and block synchronization.

## Confirmation

Check that SSH and `domyjob doctor` use the generated login and pinned key for each peer.
