---
name: monochrome-design
description: >-
  Apply the user's black-and-white design preferences to interfaces, websites, diagrams, documents, and other visual artifacts.
  Use for visual design and design review, with literal copy and explicit typographic hierarchy.
---

# Monochrome design

Apply these defaults to every visual design task.
Explicit requirements for the current artifact take precedence.
Applicable recommendations are requirements under the common agent policy.
Use `source-bound-interface-design` to establish applicability, trace decisions to primary sources, and resolve conflicts before implementation.

## Task and information structure

Review the complete task and every affected page before changing isolated visual details.
Organize information by its actual relationships and the decisions the reader needs to make.
Use headings, lists, definition lists, and groups with matching semantics instead of concatenating structured data into repeated strings.
Keep repeated facts consistent through a shared model.
Make the primary action, prerequisites, costs, and resulting state clear.
Keep enough guidance for a person entering an empty screen to recognize the primary action.
Use examples or short instructions when the task needs them, and keep examples separate from saved user content.
Preserve familiar navigation, control placement, and exits instead of hiding every secondary action inside nested disclosures.
Default reading interfaces to one column, especially on narrow screens.
Extra width alone doesn't justify parallel cards, independent reading paths, or columns of metadata.
Keep a table when the data relationships require its rows and columns.

For public-facing browser content, use an 18 CSS pixel default for body text and action labels, expressed in relative units.
The user selects 18 pixels as a reading preference.
The Digital Agency's [typography guidance](https://design.digital.go.jp/dads/foundations/typography/) permits a smaller baseline.
Choose a coherent heading scale and bounded line length around the actual content.
Keep browser font preferences, enlargement, and spacing overrides effective.
Use a unitless body line height of 1.75 and separate adjacent reading paragraphs by at least one and a half line boxes.
Keep reading measures near 40 full-width Japanese characters or fewer, while distinguishing prose from compact labels and tabular data.
Use at least 48 by 48 CSS pixels for standalone browser targets.
The target size and typography defaults are personal preferences.
Apply the [inline exception](https://www.w3.org/TR/WCAG22/#target-size-minimum) to prose links.

## Visual language

Use black and white for authored text, surfaces, controls, and rules.
Exclude other colors, gray steps, tints, shades, gradients, shadows, translucent surfaces, faded text, filters, and blending.
Keep visible controls and metadata at full opacity.
Browser text antialiasing and native rendering aren't authored gray styling.

Convey hierarchy through font size, weight, spacing, alignment, grouping, solid rules, and underlines.
Make each visual distinction communicate content, an action, a relationship, or a state.
Remove ornamental badges, decorative symbols, and visual effects that communicate none of these.
Keep selected, inactive, error, and focus states explicit through text, typography, boundaries, or shape instead of color or fading.
Keep labels readable and focus indicators visible.

Choose link decoration by role and context using the [link and disclosure criteria](../source-bound-interface-design/references/web-interface-evaluation.md#links-and-disclosures).
Keep prose links recognizable before hover or focus, and underline the label without extending the line across its icon or gap.
Give navigation links and disclosure controls distinct visible cues.

## Copy

Make the primary heading identify the current task, content, or location.
Repeat a product name only when the surrounding window or navigation doesn't identify it.
Write short labels that name the content, operation, or state.
Exclude slogans, poetic hero copy, vague promises, motivational language, and decorative introductory text.
Add explanatory text only when it helps the reader understand the information or make a concrete decision.
Treat icons and imagery as communication, and use them only when their meaning is clear.
Use visible labels for unfamiliar actions.
Familiar controls can use a named icon in its conventional position when the task and primary guidance support it.
The [W3C close-button example](https://www.w3.org/WAI/WCAG22/Techniques/aria/ARIA14#example-1-a-close-button-in-a-dialog) uses a top-right × with `aria-label="Close"`.
Keep an icon and its label in one interactive target, and hide a redundant decorative icon from assistive technology.
Apply the user's rule that every interactive control has a meaningful icon.
Use an adjacent icon for fields and editing surfaces that can't contain one.
Native checkboxes, radio buttons, and media controls can supply their own recognizable icon.
An icon alone doesn't explain an unfamiliar operation or repair unclear information structure.
For object lists, the user's default is a recognizable type icon beside every entry's name.
Use familiar folder and link icons, and keep the link icon while a site image is missing, loading, or invalid.
Reserve consistent icon space across rows instead of generating initials or numbers that can resemble counts.
The user applies the per-entry icon default to object lists.
Form labels and prose use icons when their task calls for them.
Cite the primary sources in `source-bound-interface-design` for structure, form controls, accessibility behavior, and copy.

## Verification

Inspect desktop and narrow layouts with the primary task visible immediately.
Exercise starting from an empty state, the first complete action, cancellation, and return to in-progress work without relying on an explanation outside the interface.
For writing interfaces, exercise long text, line wrapping, composition, and scrolling with the actual input position visible.
Review the full task, information relationships, visible labels, action outcomes, and relevant states using the source requirements.
Check text resizing, text spacing, keyboard focus, and target size for browser interfaces.
Applicable requirements remain mandatory even when a palette scanner can't check them.
When implementing a browser interface, run end-to-end browser tests through the project's required check command.
Include design assertions and actual interactions in those tests.
Inspect parsed style sheet rules and computed styles, including relevant states and pseudo-elements.
Reject authored colors other than black and white, gradients, shadows, partial opacity, filters, and blending.
Run prohibited fixtures and a valid black-and-white fixture to check that the scanner rejects each prohibited style and accepts the valid example.
Confirm that the primary heading identifies the task or location without redundant branding.
Use native object properties for other artifact formats and state any inspection limit.

Don't test screenshots for exactly two pixel values, because text antialiasing creates intermediate pixels.
Don't claim that a palette check establishes semantic clarity or detects arbitrary poetic language.
Review every visible phrase and visual distinction for its concrete meaning.
Keep the reusable preference here and the format-specific checker in the project's maintained tooling.
