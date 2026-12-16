---
name: command-line-verification
description: >-
  Verify builds, deployments, domain records, and service settings through documented commands and service APIs instead of a graphical session.
  Use for operational checks and for the decision whether a check needs a browser or a desktop window.
---

# Command-line verification

Use the project's maintained commands and the provider's documented CLI or API to inspect the intended resource.
Check a deployment through its public protocol, an app bundle through its metadata and signature, and user workflows through the project's automated tests.
Capture a requested simulator screenshot with the test runner or the simulator command, as [screenshots](../screenshots/SKILL.md) describes.

Open a browser, inspect a desktop window, or automate a graphical session only when the user explicitly requests that graphical check.
An unavailable command, missing authentication, or a web-only provider feature leaves the check pending.
Name the exact operation and the access it needs, keep credentials in the project's designated configuration, and continue the work that can run independently.

## Foldable simulator

Change the simulated hinge angle of iPhone Duo with the [hinge CLI](https://github.com/artemnovichkov/hinge/tree/v0.3.1), because `simctl` and `devicectl` offer no command for it.
Capture the display that shows the app with `hinge screenshot FILE`.
A foldable has two displays, so `xcrun simctl io DEVICE screenshot` fails until `--display` names one.
