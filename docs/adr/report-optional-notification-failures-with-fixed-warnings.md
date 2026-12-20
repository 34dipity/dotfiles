---
status: superseded
date: 2026-10-14
changed_by: [remove-the-spoken-development-notifications.md]
---
# Report optional notification failures with fixed warnings

## Context

The [notification queue decision](speak-fixed-development-events-through-an-optional-desktop-queue.md) preserves the operation's result and streams when notification fails.
Silently discarding an unexpected failure prevents diagnosis.
Formatting arbitrary errors can expose command arguments, private paths, or notification identities.

## Decision

Preserve the primary operation's result and standard output.
Report unexpected notification failures on standard error with a fixed operation name and fixed warning text.
Never render an arbitrary error value, command, payload, path, or request identity.
Keep disabled notifications, unavailable desktops, missing recordings, and rejected malformed requests quiet.

## Alternatives

Discarding every failure would preserve streams while hiding faults in enabled notifications.
Printing the original error would expose values outside the notification contract.
Failing the primary operation would give an optional service authority over development gates.

## Consequences

An enabled notification can emit a diagnostic without failing the primary operation.
The fixed warning omits detailed error causes to preserve privacy.

## Confirmation

Boundary tests checked the quiet cases and exact warnings until the removal.
