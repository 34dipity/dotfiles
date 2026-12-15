---
name: soft-depth-design
description: >-
  Design and build a browser interface in the soft depth look: raised controls and sunk fields on one tinted base, an icon on every control, one accent, motion that answers an act, and a light and a dark scheme held by contrast tests.
  Use when the user explicitly chooses the depth look for an artifact; monochrome-design remains the default otherwise.
---

# Soft depth design

Use this design when the user explicitly chooses the depth look for an artifact.
The monochrome-design skill states that explicit requirements for the current artifact take precedence, so the choice selects this look for that artifact only.
Keep monochrome-design for every other visual task, and keep its rules for structure, font size, line length, and target size here.
Record the choice in the project's instructions and in an ADR, so later work keeps the look.
Use `source-bound-interface-design` for structure, forms, and copy, and cite each page beside the rule that applies it.
Read [the sheet's tokens and shadows](references/tokens.md) for the approved values and the formulas behind them.

## The look

Set every screen on one faintly tinted base, which is light or dark as the system prefers.
A white base can't show a light edge, so the tint makes depth possible.
Depth is the whole look: what a reader can press stands out from the base, and what takes input or stays put sinks into it.
Light falls from the upper left, so a raised edge is light there and its shadow falls to the lower right, and a hollow reverses both.
Draw no border, and keep the base's own color as the fill of every card, control, and field.
Build each shadow once as a named composite, and let every rule take a composite by name.
Give a control a pill shape and a card a generous radius.
A pressed control and an open fold sink.
Fill the one main action of a page with the text color, and give its label a token of its own, because the fill turns light in the dark scheme.

Make every link a raised button with an icon when no link sits inside a sentence.
A review turned down underlined links and visible borders, and asked for an icon on every interactive element.
Keep two quiet exceptions: the service's name, and the links that end every page.
The links that end every page stay small and flat, and they keep their icons, their order, and their size as targets.
A row of large raised links at the foot of every page weighs on each page, and a review asked for a quieter one.

Put one icon inside every link, button, fold, and field label.
Take the icons from one licensed set, serve its notice, and keep any icon drawn for the project apart from the set's unchanged shapes.
Draw a missing icon on the set's grid and with its line.
Keep one small ornament as the one strong color, and let no rule use that color for anything else.

Lay a collection out as tiles when each item deserves its own moment, and open one item on a page of its own.
Give a tile a mark that shows the state the reader came for, such as mail that waits.
A letter of the item's name, or one icon repeated on every tile, gives a reader nothing to go by.
Give a container a different shape from the things it holds.
A project marked by an envelope beside notes marked by envelopes confused a review, and a mailbox for the project ended the confusion.
Name each state in text beside its shape, so no reader depends on an icon or a color, for [success criterion 1.4.1](https://www.w3.org/TR/WCAG22/#use-of-color).

## Contrast

Hold text to 4.5 to 1 with the base for [success criterion 1.4.3](https://www.w3.org/TR/WCAG22/#contrast-minimum).
[Success criterion 1.4.11](https://www.w3.org/TR/WCAG22/#non-text-contrast) asks 3 to 1 of what a reader needs to identify a control.
A raised control has no edge of that contrast, and its label and icon identify it.
The [Understanding document](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html) says a control with visible content needs no boundary around its hit area.
An empty text field has no such content, so give it a hard lip without blur that keeps 3 to 1 with the base.
A shadow list paints its first entry on top, so list the lip first, and list the ring of a refused field first.
Mark the focus by a solid outline that stands off from the control, and never by a glow.

## The dark scheme

Name every color once for a light system and once more inside one `prefers-color-scheme: dark` block, and declare `color-scheme: light dark`.
Keep the same depth in the dark: an edge lighter than the base, and a shadow darker than it.
No line darker than a dark base shows on it, so make the field's lip light there.
Run the light lip along the far edges of the hollow, where light from the upper left would catch its rim.
A custom property resolves on the element that declares it, so a composite built on the root never takes a token overridden further down.
Put the dark block after the light rules, and redeclare in it any composite whose shape changes.
Let an embedded third-party widget follow the system's theme where it offers one.

## Motion

Let motion answer an act or mark a change of state: a hover, a press, a refusal, a fold that opens, a copy, an opening, a sending.
Move nothing merely because a page loads, repeat nothing, and let nothing follow the pointer.
A review withdrew a decoration that followed the pointer and a colored glow on focus, and then asked for motion on acts.
Change `transform` alone, so nothing fades, no text loses contrast on the way, and the browser can composite every frame.
Keep each motion under one second.
Put every animation and transition inside one `prefers-reduced-motion: no-preference` block, so stillness is the default.
Lift a control under the pointer only inside `hover: hover`, so a tap never leaves one lifted.
[Success criterion 2.2.2](https://www.w3.org/TR/WCAG22/#pause-stop-hide) asks for a way to stop motion that starts by itself and lasts more than five seconds.
[Success criterion 2.3.3](https://www.w3.org/TR/WCAG22/#animation-from-interactions) asks, at its highest level, that a reader can turn off motion from interaction.
Read [the sheet's tokens and shadows](references/tokens.md) for a burst built from transforms alone.

## Enforce in the project's gate

Add a style test that reads the sheet, because a browser accepts every departure from the look.
Refuse a color outside the token list, a token that one scheme lacks, a drawn border, a gradient, and a font the page has to load.
Compute each pairing's contrast in both schemes, with the lip blended over the base.
Refuse motion outside the reduced-motion guard, an animated property other than `transform`, and a motion longer than one second.
Sweep every page's markup for one icon in every control.
In a browser, find every control raised and every field sunk without a border, and name each exception in the check.
Run the browser audit with reduced motion, and ask for motion only in the tests of motion.
Run the accessibility scan in the dark scheme as well.
Plant a violation of each rule in the check's own tests.

## Conditional references

Read [the look in a design tool](references/design-tool.md) when a design tool holds the screens beside the code.
Read [pitfalls met in a browser](references/browser-pitfalls.md) when the look carries inline scripts, hidden controls, or state that changes behind a page.
