# Interface tests on a simulator

These observations come from Xcode 27.2 and an iOS 27.0 simulator runtime on 2026-11-09.
Check each one again before a decision depends on it.
A lead line that names another release and date governs the observations after it, and the same check applies to each.
The observations dated 2026-11-16 and 2026-11-17 cite no page: repeating the described action reproduces each one.
A lead line that counts runs marks an observation whose mechanism stays unexplained.

## Shared desktop access

Native UI tests can activate apps, send input, and take over a shared desktop.
Get explicit user permission for an agreed test period before starting local UI tests.
Prefer noninteractive unit, state-transition, transport-failure, and server-contract tests during development.
Choose UI automation for a concrete framework or accessibility question left open by lower-level tests.
Choose the execution environment after deciding whether the UI check answers that question.
Treat CI placement and test necessity as separate decisions.
When UI automation is optional, keep its test bundles out of standard app schemes.
Give UI diagnostics an explicit scheme and verify the generated Test action.
Use the project generator's resolved target types to reject UI bundles in standard unit-test schemes.
After a UI failure, narrow the next run to the affected component or scenario.
Require a new defect, changed behavior, or unresolved concern before repeating passed coverage.
A repository lock protects only that checkout, so coordinate with other machine users before an authorized local run.
On a stop request, interrupt the runner before other work.
Verify that the runner and its input processes have exited.

## Parallel simulator jobs

Observed on the 27.2 simulator runtimes on 2026-11-16 and 2026-11-17:

Three or more simulator test jobs at once on one Mac produced failures that the same tests didn't show with at most two jobs.
The results showed `Test crashed with signal kill` or `signal term` before a connection.
An accessibility audit ended with error `-56`, `Audit failed to complete in time`.
Taps had no effect, and picker wheels stopped short of the requested row.
The comparison supports load on the Mac as the cause without identifying the scarce resource.
Count the running simulator jobs before reading one of those failures as a defect in the app or the test.
To reproduce, run one passing suite as two jobs and then as three or more jobs on the same Mac.
Treat the resulting bound as a capacity limit of that Mac, keep the jobs within it, and measure it again on another machine.
Use `reliability` to classify such a failure and `resource-coordination` to share the machine.

## Crash report from a Mac process with the same name

Observed in two runs of simulator tests on the 27.2 runtimes, during 2026-11-16 and 2026-11-17, with no explained mechanism:

In the first run, two tests on an iPhone simulator failed with `Critical process NAME crashed in (null)`, where the placeholder stands for the app's process name.
The app under test kept running and produced no crash report of its own.
A Mac build of the same app, with the same process name, crashed on the host during that run.
In the second run, 10 of 18 simulator tests failed with that message alone, and every interface step of those tests passed.
The crash log that XCTest attached to each failed test held the single line `CrashReporter did not produce detailed crashlog, most likely because of rate limiting.` and nothing else.
The simulator's own log for that run showed the app exiting by `SIGTERM` alone, from the test's own `terminate()` calls.
That log showed no exit from a trap or an `abort`.
The host's `~/Library/Logs/DiagnosticReports` held reports with the same process name whose `procPath` named a Mac build and whose capture times fell inside the run.
Those reports came from a Mac build that kept crashing in another experiment.
The same pass ran clean right after the Mac experiment ended.
In both runs the message coincided with crashes of the Mac build, and neither run explains how the message arises.
Before treating the message as a crash of the app under test, read `procPath` and `captureTime` of the host's reports with that process name.
Search the simulator's log for signal exits of the app with `xcrun simctl spawn DEVICE log show --start START --end END --predicate 'eventMessage CONTAINS "BUNDLE_ID" AND eventMessage CONTAINS "exited"'`.
While simulator tests of an app run, keep a Mac build of the same app that can crash from running.

## Environment

`simctl ui DEVICE appearance` and `simctl ui DEVICE increase_contrast` switch the appearance and Increase Contrast.
`XCUIDevice` didn't change the appearance on that simulator, so the test command switches both around each pass.
The command restores the defaults after a failed pass as well.
`simctl ui` has no option for Reduce Transparency or Reduce Motion.
Check the device inspector before treating a missing command option as a missing capability.
Report both settings as unverified until the app shows their effect.
Launch arguments choose the language, the region, and the text size of one test.
Xcode 27.2 holds no Simulator app, so `open -a Simulator` fails there.
The observed Device Hub app has bundle identifier `com.apple.dt.Devices` and exposes simulator settings through its inspector.
Finding a setting doesn't verify its effect on the app.
A simulator runs the release of its runtime.
The deployment target's own release stays unverified until a runtime or a device of that release runs the app.

Observed with Xcode 27.2 on macOS 27.2 on 2026-11-12:

iOS 26.0 and 26.0.1 shared a runtime identifier.
Choose the runtime bundle path in `simctl create` when identifiers are ambiguous.
Before counting a pass, verify `SIMULATOR_ROOT` and `SIMULATOR_RUNTIME_VERSION` with `simctl getenv DEVICE VARIABLE`.
Reserve peak storage for runtime downloads, export staging, dyld caches, and fresh devices before adding a runtime.
After `simctl runtime delete` reports an unreclaimed MobileAsset, follow its `scan-and-mount` recovery and wait for the requested build to reappear before deleting the returned image identifier.
Check booted devices' runtime roots before deleting the image added for the task.

## Launch state

Observed after the installation of a test build on the iOS 27.2 simulator runtime on 2026-11-16 and 2026-11-17:

After `xcodebuild test` installed a new build, the system started the app in the background within a second.
The start happened while a Live Activity of the app existed on the simulator.
An ended activity counted too, for as long as its dismissal policy kept the summary.
The test then drove an app that lacked the scenario's launch arguments.
The process manager's log showed one tracked process, started at install time.
That log supports the reading that `XCUIApplication.launch()` adopted the process that the system had started.
Call `terminate()` on the app before setting its launch arguments and calling `launch()`.
End each Live Activity of a test scenario with an immediate dismissal, so that none outlives the test.
To reproduce, leave a Live Activity on the simulator, run `xcodebuild test` with a new build, and compare the process start with the test's launch.

## System language and missing glyphs

Observed with Xcode 27.2 on 2026-11-12:

App launch arguments for `AppleLanguages` and `AppleLocale` left the simulator's system language unchanged.
For a system-language test, change the owned simulator's preferred languages, restart it, and read back its system preferences.
Launch the app without language overrides and restore the original preferences before unrelated tests.
When glyphs are missing, compare the same language in the home screen and Settings before changing the app.
A fresh iOS 26.0 simulator also lacked Chinese glyphs in system apps, while an iOS 26.4 simulator rendered both the system and app text.
The public Core Text probe reported unmapped Chinese glyphs on iOS 26.0 and valid mappings on iOS 26.4.
The comparison isolated an environment difference without establishing the behavior of physical devices.
Preserve that distinction when selecting a supported runtime for local verification.

## Framework callbacks

Core Text's [font descriptor matching handler](https://developer.apple.com/documentation/coretext/ctfontdescriptormatchfontdescriptorswithprogresshandler(_:_:_:)) runs on a private serial queue, as the `progressBlock` parameter explains.
In the same observed environment, a Swift 6 handler at the top level inherited `MainActor` isolation and trapped on that queue.
An explicit `@Sendable` handler removed the isolation trap in the same font probe.
Read a callback's queue contract before relying on inherited actor isolation.
Successful compilation with warnings as errors didn't detect the mismatch.

## Elements

Drive the screens by accessibility identifier, so one scenario runs in every language.
A container's identifier can replace identifiers of its children.
Give the label and each action of a `ContentUnavailableView` an identifier of its own.
A `LabeledContent` as the label of a button in a list gave the button an empty accessibility label.
A confirmation that opens from its button shows no button with the cancel role on an iPhone.
A list makes its rows on demand, so a row under the first screenful doesn't exist until the list scrolls to it.
At the largest text size, require an element near the top of a screen and scroll before checking the rest.

Observed for scroll drags on the iOS 27.2 simulator runtime on 2026-11-16 and 2026-11-17:

A fast `press(forDuration:thenDragTo:withVelocity:thenHoldForDuration:)` drag without a final hold let the list coast after the release.
In landscape on an iPhone, the window was about 400 points tall, and one such drag moved the list by more than a window.
A row that the list makes on demand then passed between two existence checks.
A search for that row failed in a full pass while a shorter run passed.
The search passed with a hold of 0.3 seconds at the end of each drag, steps of half a window, and a bound of 40 steps.
Search such a list in steps shorter than the window, and stop the list before each existence check.
To reproduce, search a long list in a short window with fast drags and no hold, and log the rows that each check finds.

## Keyboard dismissal

Observed with Xcode 27.2 and iOS 27.0 on 2026-11-12:

A keyboard remained in the test hierarchy after a dismissed sheet had removed its toolbar.
Requiring the removed dismissal button failed a valid cancellation.
A helper that [waited for the keyboard to disappear](https://developer.apple.com/documentation/xcuiautomation/xcuielement/waitfornonexistence(timeout:)) accepted the cancellation.
When the button existed, the helper still [waited](https://developer.apple.com/documentation/xcuiautomation/xcuielement/wait(for:toequal:timeout:)) for both `isEnabled` and `isHittable` to return `true` before tapping it.
The functional suite covered sheet cancellation and numeric input at the largest text size in all four supported languages.
For a helper used during dismissal, require the keyboard to disappear even when its dismissal button is absent.
[Wait for a required dismissal control to appear](https://developer.apple.com/documentation/xcuiautomation/xcuielement/waitforexistence(timeout:)) before treating it as absent.
A single `exists` read doesn't wait for a control that appears after the keyboard.

## System screens

The system's file picker belongs to another process.
The picker opens a file from a tap on the file's cell, and a tap on the name alone left the picker open.
The picker asks before it replaces a file, and SpringBoard owns that question.
Find its buttons through `XCUIApplication(bundleIdentifier: "com.apple.springboard")`.

## Widget timelines, date text, and Live Activities on a simulator

Observed on the iOS 27.2 and watchOS 27.2 simulator runtimes on 2026-11-16 and 2026-11-17:

`xcrun simctl get_app_container DEVICE BUNDLE groups` printed the path of each app group container.
`xcrun simctl spawn DEVICE defaults write "GROUP_PATH/Library/Preferences/GROUP" KEY -data HEX` wrote into the group defaults that an extension reads.
A widget that existed before the `defaults write` command kept its first timeline.
A widget of the same kind placed after that command kept that timeline too.
Write the data before the first widget of that kind exists, on an erased simulator.

`Text(_:style:)` with `.timer` and `Text(timerInterval:countsDown:)` kept one reading in a Home Screen widget across screenshots 20 seconds apart.
The same view counted in a watch face on the watch simulator.
A Live Activity counted in the Dynamic Island of the same iPhone simulator.
No device run checked the Home Screen widget, so the still reading supports no rule about devices.

`Color.accentColor` inside the widget extension drew system blue in the Dynamic Island.
A color read by name from the extension's asset catalog drew the app's accent.
An activity started while the app ran on a clock fixed at an earlier date showed as stale at once and left the island empty.
Run a test scenario that starts an activity on the system clock.
`Activity.activities` kept an ended activity for as long as its dismissal policy showed the summary.
Filter on `activityState` for `.active` and `.stale` before concluding that an activity is showing.
The launch state section explains why a test scenario ends its activities with an immediate dismissal.

A press of 1.5 seconds on the Dynamic Island's compact presentation opened the expanded presentation.
A tap on a button of the expanded presentation landed beside the button while the presentation grew.
Wait until two reads of the button's frame, a quarter of a second apart, agree, and then tap.
The island closed after a tap on a button that runs an intent, so read the effect inside the app.
`XCUIDevice.shared.perform(NSSelectorFromString("pressLockButton"))`, sent twice, showed the Lock Screen.
The selector isn't public, so check `responds(to:)` first and skip the test when the check fails.
On the simulator of a folding iPhone, a press of the Home button or the side button kept the app in front.
Read `XCUIApplication.state` after the press, and skip with that reason when the app stays in front.

## Accessibility audits

`performAccessibilityAudit` calls its handler for each report, and the handler returns `true` to accept one.
Fail on every report by default, and state the reason beside each accepted kind.
A report without an element names no view, and neither the test nor Xcode's report can find one.
Run the same audit on one of Apple's apps with the same components to learn which reports the system causes.
Read the audit notes of [liquid-glass-design](../../liquid-glass-design/references/audit-behavior.md) for the reports that standard components get.
Before counting an audit without reports as a pass on visionOS, read the visionOS section.

## Document tours

Observed with Xcode 27.2, iOS 27.0, macOS 27.2, and watchOS 27.2 on 2026-11-11:

On a shared Mac, simulator and native UI tests can take over the interactive session.
Treat exclusive input and focus as a separate resource from CPU and memory.
A broad time or compute allowance doesn't reserve the interactive session.
Use an isolated runner or an explicitly coordinated window for tests that control the session.
Don't repeat interactive E2E while other agents use the same session.
After a stop request from the user, cancel the active run, stop only its owned processes, and verify that they exited.
Keep the interrupted result incomplete and require a new instruction before resuming UI tests.

Each `-only-testing` selector adds tests to the selection.
Adding a method selector doesn't narrow a class selector that a project runner already supplies.
Exclude unwanted methods with `-skip-testing` and verify the executed test names before counting a matrix pass.

For an iPhone document whose statements fit the viewport, require every statement to become fully visible between the floating bars before counting it as read.
Repeated audits reset the scroll position on the iOS simulator during that document's tour.
Record reached statements before auditing and move toward the next unread statement.
Capture text frames and screenshot pixels before the contrast audit, then match reports to unique captured elements.
A frame queried while handling a report can belong to the reset viewport.
Keep missing or ambiguous matches fatal and verify the document at the largest text setting as well.

The [sidebar adaptable style](https://developer.apple.com/documentation/swiftui/tabviewstyle/sidebaradaptable) places tabs at the top on iPad and at the bottom on iPhone.
Compute document viewports and audit occlusion checks from the bars' actual positions.
Treating every tab bar as a bottom bar inverted the iPad viewport and exempted uncovered text from audits.
Fixtures for top, bottom, and absent tabs and iPad tours in four appearances verified the correction on 2026-11-11.
Require rectangle [intersection](https://developer.apple.com/documentation/corefoundation/cgrect/intersects%28_%3A%29) in both dimensions before exempting covered text.
A vertical threshold exempted a title beside a top tab bar and text below a bottom bar.
Regression fixtures verified the rectangle classification on 2026-11-11.
Keep any exception for offscreen scrolling content separate and restricted to known content, so an uncovered title's failed measurement remains fatal.

VoiceOver grouping and XCTest descendant lookup can differ.
A [combined group](https://developer.apple.com/documentation/swiftui/accessibilitychildbehavior/combine) kept one VoiceOver stop while contrast reports still identified its child text on the observed simulator.
Match the reported identifier to the captured hierarchy rather than inferring the query from VoiceOver grouping alone.
For known primary document text that fits fully in the captured viewport, screenshot measurement can check a contrast report after the audit moves the viewport.
Require the applicable contrast ratio and keep unrecognized elements, ambiguous bounds, and failed pixel measurements fatal.

For Watch document tours, turn the Digital Crown in small increments through [XCUIDevice](https://developer.apple.com/documentation/xcuiautomation/xcuidevice) and require every statement to become reachable.
Calling `XCUIElement.swipeUp()` skipped intermediate statements on the 40 mm simulator.
The Crown tour reached every statement at the largest requested text setting.

Mac static text can expose its readable text through `XCUIElement.value` while `label` is empty.
Check the text attribute that the platform supplies and keep missing readable text fatal.

## String Catalog in a package

A package target takes a String Catalog as a processed resource, with a default localization in the manifest.
`swift test` on a Mac builds the catalog, so package tests read every language through `Bundle.module`.
A test that parses the catalog file can require each key in each language.

## Native Mac interaction and presentation

Observed with Xcode 27.2 on macOS 27.2 on 2026-11-11:

Use `XCUIElement.click()` on Mac and activate the app before sending keyboard input.
A raw `tap()` on a Mac toolbar button didn't perform the expected dismissal in a native SwiftUI sheet, while `click()` did.
Use the platform's text and control roles in queries.
A list button can expose its combined title and date as its label without exposing separate static-text descendants.

An initial connection view in a Mac `NavigationStack` closed the main window when it called `dismiss()` after success.
Distinguish initial, modal, and settings presentations before dismissing a completed operation.
Test the resulting main window, because a server connection can succeed while the app window closes.

A native Mac list sheet had no usable content height until the view specified `.presentationSizing(.page)`.
Use the system's [presentation sizing](https://developer.apple.com/documentation/swiftui/view/presentationsizing(_:)) for the content: page sizing for lists and form sizing for forms.
Verify visible and reachable controls in the actual presentation instead of fixing the sheet with arbitrary dimensions.

For shareable Mac screenshots, capture the app window with `app.windows.firstMatch.screenshot()`.
An app screenshot included the surrounding desktop on the observed system.
Keep failure attachments private when the test framework also captures the desktop.

A Mac launch argument for `AppleInterfaceStyle` didn't select the requested Light appearance in the observed app.
Verify the rendered window instead of counting a requested appearance as an exercised appearance.
An isolated debug test session can choose standard Aqua and Dark Aqua through [NSApplication.appearance](https://developer.apple.com/documentation/appkit/nsapplication/appearance).
Keep ordinary launches on the system appearance and leave global preferences untouched.

Pair a container label with [accessibility containment](https://developer.apple.com/documentation/swiftui/accessibilitychildbehavior/contain) when its child controls need separate names.
A label alone on a content-unavailable view propagated the same name to the child action on the observed system.

The Parent/Child audit reported an element-free mismatch in Finder's Go to Folder input on macOS 27.2.
Compare an opaque report with the same standard interaction in a system app before changing app behavior.
Limit any resulting exception by platform, audit kind, absence of an element, and the tested presentation.
Keep reports that identify an app element fatal.

Serialize reads and exports for each result bundle.
Concurrent summary and activity reads on Xcode 27.2 failed while moving `database.sqlite3`.
A sequential retry succeeded.

## Windows, scrolling, and audits on the visionOS simulator

Observed on the visionOS 27.2 simulator runtime on 2026-11-16 and 2026-11-17:

`app.windows.firstMatch` returned the ornament of the tab bar, so the test picked the largest window.
A drag between window coordinates scrolled nothing.
`swipeUp(velocity:)` and `swipeDown(velocity:)` on the list element scrolled the list.
`app.screenshot()` cropped from the corner of the scene.
A screenshot of the largest window showed the window with its ornaments.
`adjust(toPickerWheelValue:)` didn't compile for visionOS.
Flicks on the wheel, with a read of its value after each one, reached the requested row.
A press-and-drag on the wheel sometimes moved the enclosing form instead.
`performAccessibilityAudit` returned no report at all and logged `Manual screenshots are not supported`.
A tour there verifies nothing about accessibility, so report accessibility on visionOS as unverified.
To reproduce, run a UI test of a tabbed app with a list and a picker wheel on that simulator, and log each result.

## Native form diagnostics

Observed with Xcode 27.2 and iOS 27.2 on 2026-11-11:

A minimal SwiftUI form with a long text-field prompt and an icon button reproduced clipped-text predictions.
The icon button's complete label was visible at the largest accessibility size.
The same probe's plain text and text-only button produced no report.
Keep framework probes outside the project gate, and compare the actual component before accepting a prediction.
Preserve every predictive report and the app screen for direct review at the largest text setting.
Keep text clipping unverified until the direct review finishes.
A successful operation test doesn't establish that text avoids clipping.
An isolated `UIHostingController` predicted three lines for a label that the list displayed in two.
Treat a measurement as an unsuitable oracle until its hosting environment reproduces the actual component's layout.
Standard single-line fields scroll horizontally, so distinguish horizontal scrolling from insufficient line height.

A workspace field inside `LabeledContent` exposed its label twice.
Adding an explicit accessibility label gave the standalone field its expected name.
Require the resulting spoken label exactly once.
The [inline toolbar title mode](https://developer.apple.com/documentation/swiftui/view/toolbartitledisplaymode(_:)) kept the form's complete title visible at the largest text setting.
System button roles provide standard Cancel and Close presentations.

An iPhone confirmation dialog omitted its custom cancel-role button.
Use the native outside-tap cancellation route and verify the field's value before continuing.
Read test activities when a result summary reports only an earlier audit failure.
One summary omitted a later failed label assertion that the activities recorded.

On iOS 27.2, a window dismissal confirmation didn't intercept a SwiftUI sheet's interactive dismissal.
A native [presentation delegate](https://developer.apple.com/documentation/uikit/uiadaptivepresentationcontrollerdelegate/presentationcontrollerdidattempttodismiss(_:)) prevented the dismissal and requested a standard confirmation dialog.
The focused workflow verified label identity, retained input, outside-tap cancellation, interactive dismissal confirmation, and return to the collection.
Forward the original delegate's dismissal notifications to preserve SwiftUI's presentation bookkeeping.
Capture field bounds before an audit changes the sheet's layout.
