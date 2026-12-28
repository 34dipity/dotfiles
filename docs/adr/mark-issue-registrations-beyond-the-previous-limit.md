---
status: proposed
date: 2026-12-28
---
# Mark issue registrations beyond the previous limit

## Context

[Issue 935](https://github.com/34dipity/dotfiles/issues/935) shows that 62 branches can hold 64 registrations.
The [previous writer](https://github.com/34dipity/dotfiles/blob/53def4fbb58aa206aed0aaa1d8139ecd112af039/crates/platform/src/issue_context.rs#L605-L663) refuses to save longer lists after a [restack](carry-issue-contexts-through-leased-restacks.md) moves a branch or a registration consumes an approval.

## Decision

Write schema 2 when the shared manifest holds more than 64 registrations.
Otherwise, write schema 1.
Read both versions and reject unknown versions.
Keep signed receipts unchanged.

## Alternatives

Schema 1 alone permits incomplete writes after rollback.
Schema 2 alone blocks rollback even for short lists.

## Consequences

Older tools refuse expanded manifests before restacking or consuming approvals.
Older edit guards also refuse access.
Finish active operations and update all worktrees before exceeding 64.
Delay rollback until a save restores schema 1.

## Confirmation

Compare versions and receipts at 64, 65, and again at 64.
Check that the previous reader refuses only the longer list.
Reconsider if worktrees need concurrent writes from different versions.
