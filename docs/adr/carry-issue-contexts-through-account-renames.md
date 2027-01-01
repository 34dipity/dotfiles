---
status: proposed
date: 2026-12-31
---
# Carry issue contexts through account renames

## Context

A [signed context](authenticate-issue-context-at-edit-and-integration-boundaries.md) names a repository and the account that controls it.
A [rename](https://docs.github.com/en/account-and-profile/concepts/username-changes) can leave the checkout and its registrations under the previous login.
A [transfer](https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository) can also redirect the previous address.

## Decision

Require a recorded login change and both addresses to resolve to the authenticated account's personal repository.
Check the repository and account IDs and authenticate every registration before changing the checkout.

Keep the original signed records.
Sign a replacement for each former name without changing the issue, branch, scope, or starting snapshot.
Copy any review policy before moving the origin and replacing the local manifest.
Accept an already migrated origin or matching policy on retry.
Keep ordinary destination checks unchanged.

## Alternatives

Matching a redirect alone would accept a transfer.
Checking only IDs during edits leaves two names for the same repository.

## Consequences

Migration needs GitHub access and a signing key.
A failure after the origin moves can block edits until a retry.

## Confirmation

Test a mixed manifest, a conflicting policy, a changed account, a damaged signature, and a retry.
Reconsider if GitHub supplies a verifiable account rename history.
