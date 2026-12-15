# Familiar object navigation

Apply these criteria when the primary task is saving, finding, opening, or organizing named objects.
The user's preference for a small interface guides the choice.
A sidebar or an inline tree can still serve a task that needs them.
Keep user exclusions distinct from standards, and read linked guidance again before a future decision depends on it.

## Concepts and navigation

Start with the core journey and identify what each permanent control helps the person do.
Remove unrequested modes, settings, and navigation concepts when the core journey already works without them.
Use Folder for ordinary hierarchical containers unless another term expresses a real domain difference.
Keep fixed scopes such as All, Unsorted, and Recently added when they serve distinct tasks.
Keep the root and its direct entries sufficient for an unfiled bookmark when that matches the product's organization.

Choose folder navigation or inline disclosure from the current task and confirmed user preference.
Folder navigation shows direct contents and a current-location path under the [W3C breadcrumb pattern](https://www.w3.org/WAI/ARIA/apg/patterns/breadcrumb/).
Make ancestors operable, identify the current location, hide decorative separators from assistive technology, and keep long paths readable under the Digital Agency's [breadcrumb guidance](https://design.digital.go.jp/dads/components/breadcrumb/usage/).
Inline disclosure instead needs the state and keyboard behavior of the [disclosure pattern](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/).
Give one hierarchy action one clear activation target rather than splitting the same action between an icon and a name.

## Names, icons, and metadata

Keep names primary, following [Apple's list guidance](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables), especially its title-focused alternative to large rows.
Show addresses, dates, counts, and repeated type labels when they help distinguish entries or choose an action.
Otherwise keep complete values in details or editing controls and keep hidden metadata searchable when the task needs it.
A long address must remain complete in details without forcing a permanent URL column.
Use `monochrome-design` for the user's per-entry icon preference and consistent fallback behavior.
Pair each icon with the visible name in one target under the Digital Agency's [icon guidance](https://design.digital.go.jp/dads/foundations/icon/accessibility/).

## Controls and state

Use the platform's familiar pointer interaction across the intended row, with an equivalent keyboard operation under the [W3C keyboard guidance](https://www.w3.org/WAI/WCAG22/Understanding/keyboard.html).
A folder row that requires double-click must also open through native button activation without timed key presses.
Preserve the activation target across selection redraws so a pointer double-click reaches the same object.
Keep action menus separate from the row's primary action and prevent a double-click from opening a link twice.
When the user chooses file-manager interaction, use single pointer activation for selection and double-click for opening across names, icons, and row backgrounds.
Preserve native keyboard and assistive activation without timed gestures.
Distinguish hover, persistent selection, and keyboard focus under [Apple's focus and selection guidance](https://developer.apple.com/design/human-interface-guidelines/focus-and-selection) and [W3C state contrast guidance](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html).
Moving the pointer or redrawing a selected row must not clear selection.
Use an intentional row density around the content and target requirements instead of stretching sparse content.
Measure rendered row geometry, including virtual-list sizing elements, and give hidden measurement elements the same content constraints as visible rows.
Use controls and indicators whose behavior matches the current view.
A sort arrow must describe a working order change.

Keep related form fields in one reading column with consistent label, instruction, width, and height rules.
For choosing one folder, select one native or searchable control according to the option set under the Digital Agency's [combobox guidance](https://design.digital.go.jp/dads/components/combobox/).
Avoid presenting a filter field and a select as two independent steps for the same choice.

## Behavioral review cases

Review a root containing a folder, a nested folder, an empty folder, a long-address bookmark, and Trash.
For folder navigation, verify direct contents, ancestor return, creation in the current folder, search-result location, and recovery from Trash.
Exercise row backgrounds, names, icons, action menus, keyboard activation, selection redraws, virtual pages, enlarged text, and long paths.
A semantic accessibility press can activate a control without following the pointer's selection step.
Verify pointer selection through actual pointer events.
Check computed row height and spacing at different window sizes, rather than relying on declared style values.
Check missing, loading, invalid, and valid site images without layout shifts or generated number tiles.

Also assess a task that requires comparing two expanded branches.
An inline tree or sidebar may serve that task better, so the review must preserve the task's chosen hierarchy model.
Mechanical checks cover observable behavior.
Review familiar wording, metadata value, and semantic suitability directly.
