# Web interface evaluation

## Acceptance before implementation

Define the intended user outcome and the complete affected journey before changing the interface.
Inventory entry points, pages, reusable elements, external handoffs, empty and unavailable states, and the result of every action.
Distinguish the operator's confirmed capabilities from a booking system's actual mechanism.
Read the governing primary sources for the current task.
Use the project's maintained checks and required design records without creating a parallel reporting system.
Create a separate assessment only when the user requests it.

Choose applicable criteria from their exact source passages and conditions.
Verify observable requirements with appropriate checks and rejecting examples.
Keep the verification confirmation short and grounded in actual results.
An unverified applicable criterion remains open.
Update the criteria when the intended experience changes, and invalidate affected results.
Don't describe advisory wording as normative when personal policy supplies the stronger adoption.

## Standards and applicability

Review every Level A and Level AA success criterion in the current [Web Content Accessibility Guidelines (WCAG) 2.2 Recommendation](https://www.w3.org/TR/WCAG22/).
Determine which conditions exist in the affected artifact, including externally hosted steps needed for its task.
Select other criteria and recommendations when the task or personal policy makes them applicable.
Use [W3C Understanding documents](https://www.w3.org/WAI/WCAG22/Understanding/) to interpret conditions without replacing the normative specification.
Check the [full-page and complete-process requirements](https://www.w3.org/TR/WCAG22/#conformance-reqs) before making a conformance claim.
An automated scan, local proof, or tested landing page supplies no evidence for an unchecked external process.

For a Japanese-language public-facing browser interface, read the relevant Digital Agency typography, layout, control, icon, and accessibility pages.
Adopt relevant reading and interaction guidance without presuming that government branding or public-service process rules govern a private interface.
For task structure, consult relevant primary guidance, such as the [British government layout guidance](https://design-system.service.gov.uk/styles/layout/), [United States Web Design System principles](https://designsystem.digital.gov/design-principles/), and [Nielsen Norman Group heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/).
Keep each source's conditions and alternatives rather than assembling incompatible examples into one mandatory layout.
Treat a visual reference as prior art, not as an accessibility authority.

## Content and reading structure

Review the primary task, information priority, grouping, language, fees, prerequisites, waiting state, and next action across the whole journey.
Keep essential information visible at the decision point.
Give empty states enough context to show the intended next action without creating sample user data.
Use familiar task pages and browser history when nested dialogs or disclosures obscure location and return paths.
Use the [British government accordion guidance](https://design-system.service.gov.uk/components/accordion/) to assess whether hiding content has supporting evidence.
A convenient disclosure doesn't justify hiding costs or service limitations.
Preserve meaningful relationships with headings, lists, definition lists, and actual table semantics.
Use the single reading column and typography preferences in `monochrome-design`.
Keep independently maintained facts in a shared model.

Set text, line height, line length, target size, contrast, and layout thresholds before implementation.
Distinguish the [Digital Agency typography baseline](https://design.digital.go.jp/dads/foundations/typography/) from a stronger personal text preference.
Don't select the smallest permitted size merely because an automated checker accepts it.
The [button guidance](https://design.digital.go.jp/dads/components/button/usage/) and [icon guidance](https://design.digital.go.jp/dads/foundations/icon/accessibility/) govern applicable control and label choices.
Apply the icon-label alternatives in `monochrome-design` and the [W3C close-control example](https://www.w3.org/WAI/WCAG22/Techniques/aria/ARIA14#example-1-a-close-button-in-a-dialog).
Check the icon's conventional placement, name for assistive technology, shared target, and actual outcome.
Keep visible wording for unfamiliar operations.

## Links and disclosures

Choose link presentation from the surrounding content and the action's actual behavior.
Keep monochrome prose links underlined so that the default state distinguishes them from ordinary text.
The [British government link guidance](https://design-system.service.gov.uk/styles/links/#links-without-underlines) permits removing underlines only when the context already identifies the text as a link, such as grouped header navigation.
Hover and keyboard focus must not supply the only clue that text is interactive.

The [Digital Agency link guidance](https://design.digital.go.jp/dads/foundations/link-text/) excludes a trailing external-link icon from the underline while keeping it inside the clickable area.
The user extends that treatment to decorative link icons: underline the text label, keep the icon and gap undecorated, and keep one interactive target.
Don't add a border under the whole target merely to connect separate underline fragments.
The [Digital Agency menu guidance](https://design.digital.go.jp/dads/components/menu-list/usage/) calls for distinct visual treatment when navigation and disclosure produce different actions.
Use the native disclosure marker and expanded state when selecting `details` and `summary`.

Choose regression fixtures that match the link and disclosure roles present in the affected interface.
One example is a header with grouped destination links and a language disclosure, followed by an inline contact link.
Review default, hover, keyboard focus, current-page, and expanded states at wide and narrow widths.
Include wrapped labels and text enlargement.
Confirm that the icon and text activate one action and that keyboard focus identifies the complete target.

## Interaction and responsive checks

Check names, roles, relationships, reading order, focus order, focus visibility, target geometry, and the resulting state of each action.
Exercise a first-use journey from an empty screen through the primary action, cancellation, secondary navigation, and return to existing input.
Check writing position through long input, wrapping, composition, and manual scrolling when the interface centers on text entry.
Prefer semantic HTML and verify its actual keyboard behavior.
Check browser API availability for the deployment's origin, including private HTTP deployments.
Exercise missing optional APIs at their call sites, following conditions such as the [Web Cryptography draft's secure context annotations](https://www.w3.org/TR/webcrypto/#crypto-interface).
Apply the [Authoring Practices Guide disclosure navigation guidance](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/examples/disclosure-navigation/) according to its interaction conditions.
Don't assign the menu widget role to ordinary navigation links merely because the visible label says menu.
Read the [HTML disclosure contract](https://html.spec.whatwg.org/multipage/interactive-elements.html#the-details-element) before choosing native disclosure behavior.
Navigation opened by explicit activation has different dismissal conditions from content shown on hover or focus.

Choose representative narrow, intermediate, and wide widths from the content's actual breakpoints.
Include the [320 CSS pixel reflow condition](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html), [200 percent text enlargement](https://www.w3.org/WAI/WCAG22/Understanding/resize-text.html), and [specified spacing overrides](https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html).
Check portrait and landscape layouts, keyboard operation, relevant contrast modes, resource failure, and app JavaScript being unavailable.
Add motion, authentication, input, validation, timing, and transaction checks only where the corresponding behavior exists.
Record a reason for each exclusion.

## Feedback lifetime

Keep hover, selection, and keyboard focus distinguishable without relying on color alone.
Status feedback must not steal focus under [W3C status-message guidance](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html).
Routine completion feedback can disappear when the same result remains available without a timer, as described in [W3C timing guidance](https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable.html).
Pause dismissal while the message contains keyboard focus or a pointer rests on the message.
Keep errors that need a response available for recovery and progress visible until completion.
Give a form ownership of its validation and submission errors instead of repeating them in a global notification.
Clear obsolete feedback when a later operation replaces it.
Check that background refreshes keep expired messages dismissed and that replacement messages cancel earlier timers.

## Gates and direct review

For implementation or publication, use the project's maintained commands to enforce observable criteria, including native controls without styling classes.
For a proposal or review, distinguish planned checks from completed checks without introducing unrequested project tooling.
Exercise a representative failing input and a valid example for every added checker rule.
Automate the affected browser journey with end-to-end tests in the project's required check command.
Exercise the controls, navigation, and keyboard behavior present in the journey.
Review the rendered states that the tests reach.
Check the actual outcome rather than matching a heading, selector name, or assertion count.
Preserve diagnostics, traces, and source identity for failures and final passing checks.
Keep semantic suitability, source interpretation, icon meaning, and the primary task as explicit direct review obligations.
Read every affected page and inspect the relevant rendered states.
State which assistive technologies were actually exercised and which remain unchecked.

When a design source is part of the task, reconcile its content, reusable components, typography, tokens, and responsive layouts with the implementation.
Keep the design editable and inspect the composed result.
A flattened screenshot doesn't establish synchronization of editable design objects.
Complete the applicable checks on the current source before publication or a claim that implementation is complete.
Delivery of a proposal or assessment requires an honest record of its findings and limits, not an unauthorized live transaction to remove an external unknown.
Report actual limits without representing a partial assessment as conformance.
