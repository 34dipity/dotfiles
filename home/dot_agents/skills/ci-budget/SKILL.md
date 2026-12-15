---
name: ci-budget
description: >-
  Complete applicable checks locally before one final hosted CI round, and keep hosted workflows lean.
  Use when adding or changing GitHub Actions workflows, schedules, fuzzing, mutation, proofs, or OS matrices, before authorized pushes or PR updates, and when Actions allowance runs low.
---

# Local verification before the final CI run

Design hosted workflows from [lean workflows](references/lean-workflows.md): a fast deterministic gate on every change, no schedules, and heavy checks at the release gate.
Run affected verification at the stage the project defines, following `development-assurance`.
Before release, require the full inventory on the exact candidate.
Affected evidence can't replace full-scope evidence.
Reuse current results instead of starting duplicate campaigns at commit, push, or PR transitions.
Use `formal-assurance` for reproducible verdicts and run heavy checks in the project's pinned container or documented hosted runners.
Required hosted checks and repository-required reviews remain merge gates.
Use automatic incremental CodeRabbit reviews and follow `pull-request` for an explicit merge instruction during unavailable optional review.
An active push pause overrides push authorization until the user explicitly resumes pushes.

## Prepare locally

Read the diff, workflow triggers, required jobs, and project check entry points.
Map each affected CI job to its local command and its required OS, architecture, environment, or service.
Complete every applicable check that can run locally before triggering hosted CI.
Use the current host, authorized native machines, and maintained local containers for the checks each environment supports.
Use hosted CI for required merge gates and release operations.
Before every push, answer whether every applicable local check required for that push passed, with a short reason naming the actual commands and results.
Run missing checks and fix failures before answering yes.
Repair missing tools or services, or use a justified equivalent check.
If a required local check still can't run, ask the user for the decision needed before pushing.
An unverified disclaimer grants no exemption.
Native hosts may cache artifacts and passing results for the same source within the user-side tooling boundary in `formal-assurance`.
Keep hosted-only prerequisites at their proper workflow stage, such as GitHub event permissions, OIDC, environment approval, and publication.
Local verification grants no signing, publication, paid service calls, or self-hosted runner registration.

Reuse passing check results for the same source and environment until a change or failure invalidates them.
Don't require manually authored verification receipts or detailed evidence submissions.
Run cheap checks first, and use `resource-coordination` before an expensive campaign.
Use `reliability` for intermittent failures instead of pushing until CI passes.

## Control publication

Before every push, inspect the effective hooks and the machine-local pause in [push control](references/push-control.md).
Honor the marker even where a Git client lacks the hook.
Never remove a pause, bypass hooks, change CI requirements, or add skip directives to make a push succeed.
Only an explicit user instruction resumes a pause.
Before a costly hosted run with uncertain allowance, check [Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions).

Continue local work, verification, and authorized commits during a pause.
A local commit implies no push.
Freeze the completed source after local verification.
Fetch before publishing, then publish one complete reviewable update.
Inspect push, `pull_request`, tag, and merge triggers for the hosted effects of one publication.
Target one final CI round for the completed change.
Include every required workflow and matrix job in the round.
Follow the original runs instead of launching duplicates.
Don't use intermediate pushes or repeated CI reruns to diagnose failures that local checks can expose.
If CI fails, inspect the logs, repair locally reproducible causes, and repeat affected local checks before publishing a correction.
A further run needs a locally verified correction or a resolved hosted-only failure.

Inspect the final pushed head's automatic review state without demanding a manual command or full review.
Wait for active automatic review unless the user's explicit optional-review merge instruction applies.
Report an unresolved hold or hosted gate as pending with the local result and the blocked step.
[Skipped required workflows stay pending](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/skip-workflow-runs).
