---
date: 2026-10-17
status: amended
changed_by: [remove-the-spoken-development-notifications.md]
---
# Run spoken Git commands in the matching policy companion

## Context

Speech pushed the Git frontend, which starts for every command, over its fixed binary ceiling.
The [source-matched companion](renovate-behind-a-source-matched-process.md) already ships beside it.

## Decision

Run commit, push, and the direct `post-commit` command in that companion after a compiled source-hash comparison.
Refuse a missing or mismatched companion before Git runs, without a fallback.
The managed post-commit hook starts its own runtime as a signing worker, so an incomplete installation never blocks the rollback of an unsigned commit.
[Removing speech](remove-the-spoken-development-notifications.md) returns commit and push to the frontend and keeps the rest.

## Alternatives

Raising the ceiling weakens the admission condition.
Another executable duplicates the installation and source identity boundary.

## Consequences

The direct `post-commit` command requires the companion from the same build.

## Confirmation

The [companion tests](../../crates/dotguard/tests/push_and_signing.rs) cover missing and mismatched builds.
The [managed hook tests](../../crates/dotfiles/tests/hook_postcommit.rs) cover signing and rollback without a companion.
The [process count tests](../../crates/dotfiles/tests/hook_exec_count.rs) count the worker.
