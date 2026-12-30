---
status: proposed
date: 2026-12-27
---
# Bind wiki publication to the parent issue

## Context

[Four wikis](https://github.com/34dipity/dotfiles/issues/898) still name a former login.
[GitHub publishes](https://docs.github.com/en/communities/documenting-your-project-with-wikis/adding-or-editing-wiki-pages) a push to the wiki's default branch without PR review.

## Decision

Give `pr-workflow` an explicit wiki command.
Bind the [authenticated issue context](authenticate-issue-context-at-edit-and-integration-boundaries.md) to the personal parent repository, its open issue, the wiki checkout, and named Markdown pages.
Reject forks, symbolic links, and edits outside the selected pages.
Check both remote URLs, account and parent IDs, and the default branch.
[Editing](keep-local-issue-authority-separate-from-remote-publication.md) grants no publication rights.

Show the complete diff and check prose.
Require explicit publication of the reviewed commit.
Recheck identity, scope, issue, and branch tip before one normal push.
Read back the published commit.

## Alternatives

Manual edits omit shared checks.
Keeping pages in the parent preserves PR review but requires separate publication.

## Consequences

Each publication requires live access.
An uncertain result stops further writes.
Ordinary repositories keep their workflow.

## Confirmation

Test a permitted edit.
Reject another account, a closed issue, an extra page, invalid prose, a stale tip, and a changed destination.
Revisit if GitHub adds wiki PRs.
