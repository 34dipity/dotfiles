---
name: command-line-verification
description: >-
  Verify builds, deployments, domain records, and service settings through documented commands and service APIs instead of a graphical session.
  Use for operational checks and for the decision whether a check needs a browser or a desktop window.
---

# Command-line verification

Use the project's maintained commands and the provider's documented CLI or API to inspect the intended resource.
Verify user workflows through the project's automated tests.
Where the project has no command of its own, start from these:

| Check | Command |
| --- | --- |
| Domain record | `doggo DOMAIN TYPE @NAMESERVER` |
| Deployment | `xh --headers --follow URL` |
| macOS app signature | `codesign --verify --strict --verbose=2 APP` |
| macOS app metadata | `plutil -p APP/Contents/Info.plist` |
| GitHub repository setting | `gh api repos/OWNER/REPO` |

For another service, read the setting back through the CLI or API that the provider documents.
Capture a requested simulator screenshot with the test runner or the simulator command, as [screenshots](../screenshots/SKILL.md) describes.

Open a browser, inspect a desktop window, or automate a graphical session only when the user explicitly requests that graphical check.
An unavailable command, missing authentication, or a web-only provider feature leaves the check pending.
Name the exact operation and the access it needs, keep credentials in the project's designated configuration, and continue the work that can run independently.

## Foldable simulator

Change the simulated hinge angle of iPhone Duo with the [hinge CLI](https://github.com/artemnovichkov/hinge/tree/v0.3.1), because `simctl` and `devicectl` offer no command for it.
The active display can switch up to 2.5 seconds after the angle changes, so wait until `hinge posture` names the expected display.
Then capture that display with `hinge screenshot FILE`.
A foldable has two displays, so `xcrun simctl io DEVICE screenshot` fails until `--display` names one.
