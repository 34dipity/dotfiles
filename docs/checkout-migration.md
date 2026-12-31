# Move a checkout after a GitHub login change

Preview the [checkout migration](adr/carry-issue-contexts-through-account-renames.md) from the affected checkout.

```sh
pr-workflow migrate-checkout --repo CURRENT/PROJECT --from FORMER
```

Use the current full repository name for `CURRENT/PROJECT` and the former login for `FORMER`.
The [login history](../crates/rules/src/origin_rules.rs) must link the former login to the authenticated account.
Both addresses must resolve to the same personal repository under the current login.
The checkout needs one local origin for both fetches and pushes.
The preview checks the signed issue contexts for each branch and reports the proposed origin.

Add `--apply` to copy any review policy, change the origin, and update the registrations.
The command signs each replacement with the configured Git key.
The original signatures remain in the history.
Each replacement keeps the branch, issue, starting revision, and paths.
Staged and unstaged edits stay in place.

If the command stops after moving the origin, correct the reported error and repeat the command with the same arguments.
A retry keeps a matching policy and the current origin.
A different policy at the destination stops the migration.
Run `pr-workflow change-check` to verify that the registered paths cover the edits.
