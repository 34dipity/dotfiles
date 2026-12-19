---
date: 2026-12-19
status: proposed
---

# Accept pnpm declarations without a registry release

## Context

Renovate reports `workspace:*` and the override value `-` as `unspecified-version`.
The gate reads both as selected versions without evidence, so a security update in the same manifest can't be pushed.

## Decision

Accept `workspace:*`, `workspace:^`, and `workspace:~` when the report lists exactly one other package with that name under the same pnpm lockfile.
pnpm [resolves this protocol only to a local package](https://pnpm.io/workspaces#workspace-protocol-workspace).
Accept a pnpm override whose value is exactly `-`, which [removes the dependency](https://pnpm.io/settings/dependency-resolution#dependency-type-selectors).
Refuse either record with a digest, locked version, update, or warning.

## Alternatives

Trusting every `workspace:` value is simpler but hides a misspelled package until installation.
Ignoring the package in each repository's Renovate settings leaves the extraction result unchanged.

## Consequences

Other package managers and workspace value forms stay refused.
Reconsider the rule when Renovate classifies these records itself.

## Confirmation

Tests replay both records and refuse each altered field.
The gate then accepts the report that exposed the problem.
