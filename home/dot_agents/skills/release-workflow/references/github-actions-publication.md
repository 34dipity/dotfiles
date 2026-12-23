# Publication events on GitHub Actions

Use this reference when a project publishes from the merge of its version proposal.
An ordinary merge never publishes, and the merge of a proposal needs the release approval of the project.

## Start from the push of the merge commit

For a `pull_request` event, GitHub compares the branch rule of an environment with [`refs/pull/NUMBER/merge`](https://blog.github.com/changelog/2025-11-07-actions-pull_request_target-and-environment-branch-protections-changes/).
The [documentation of `github.ref`](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#github-context) names the base branch for a merged pull request.
In December 2026, an environment that admits `main` still [refused the run of a merged pull request](https://github.com/1Password/connect-sdk-js/pull/180).
Start the publication from the push of the merge commit instead.
GitHub [blocks `pull_request_target`](https://docs.github.com/en/actions/concepts/about-actions-policies) in public repositories by default.

Find the merged proposal through the API, and check its App identity, branches, repositories, and merge commit.
A push without a merged proposal publishes nothing, and it fails when it changes the release version.
Compare the version with the commit before the whole push, because one push can hold more than one commit.
The [pull requests of a commit](https://docs.github.com/en/rest/commits/commits#list-pull-requests-associated-with-a-commit) can arrive after the run starts.
On 2026-12-23, one squash merge had none after 5 seconds and had its pull request after 11 seconds.
Run the lookup before the first tag or release, so a rerun can continue after a late answer.

## Pass credentials through called workflows

A called job reads the secrets of its environment only when the [caller passes them](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows#using-inputs-and-secrets-in-a-reusable-workflow).
A missing environment secret arrives as an empty string without an error.
Declare the secret as required in the called workflow, and pass it by name.
The declaration checks only that the caller passes the secret, so refuse an empty value before the first external write.
A rehearsal that reads the secret in its own job passes although the publication would receive an empty string.

## Check which jobs start

Test the conditions of all jobs for each event.
A failed or skipped job [skips the jobs that need it](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-jobs).
A condition with a [status check function](https://docs.github.com/en/actions/reference/workflows-and-actions/expressions#status-check-functions) such as `!cancelled()` loses the default `success()`, so it has to name each result that it requires.

When the Actions policy of a repository names one commit of an action, GitHub ends every run that uses another commit at its startup.
No pull request check shows the refusal when only the release uses the action, so keep its updates out of automatic merges.
