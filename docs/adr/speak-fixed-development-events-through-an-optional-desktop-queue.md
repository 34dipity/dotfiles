---
status: superseded
date: 2026-10-13
changed_by: [report-optional-notification-failures-with-fixed-warnings.md, remove-the-spoken-development-notifications.md]
---
# Speak fixed development events through an optional desktop queue

## Context

Short beeps don't identify which operation needs attention.
A notification must preserve development gates and never expose command or conversation data.

## Decision

Play eight prepared Japanese recordings for commit, push, and agent events.
A pure policy decides whether to queue each request, and one worker plays a bounded machine-local queue.
Playback never synthesizes speech, contacts a service, or speaks arbitrary text.
CI, SSH, nested operations, and unsupported desktops stay quiet.
Notification failures never change an operation's result.

## Alternatives

Short beeps leave the operation unidentified.
Runtime synthesis adds work to playback and gives up checked recordings.
Treating an agent Stop hook or idle event as completion confuses finished work with a refusal or cancellation.

## Consequences

Important operations are identifiable without watching each tool.
Every commit, push, and agent event starts an extra process.

## Confirmation

Boundary tests and rule proofs covered the queue until its removal.
