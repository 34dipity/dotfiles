# Projection and pacing

## Separate the reading tasks

The manuscript is a connected explanation.
The projected page is an emphasis within that explanation.
The deck's sequence should reveal the argument even when a viewer misses an oral transition, while the notes preserve the detailed reasoning.

The [W3C guidance on preparing slides](https://www.w3.org/WAI/teach-advocate/accessible-presentations/#preparing-slides-and-projected-material) recommends restrained text, readable visuals, sufficient contrast, and careful use of motion.
Its section on describing visual information asks speakers to communicate the relevant visual content without requiring a word-for-word reading.
Use those recommendations as the baseline.
Centered composition, map-shaped page markers, and incident typography below are personal preferences for the relevant style, not accessibility requirements.

## Message and hierarchy

Use one focal claim or visual relationship per page.
Separate an incident from its response when both compete for equal emphasis.
A large title with an equally large second conclusion leaves the audience without a clear reading priority.

Short copy must still identify the operation or consequence.
Replace vague reactions with a concrete event or decision.
Remove a subordinate caption when it repeats the title or introduces an unexplained fragment.
Keep a detailed graph when its topology explains the change.

Standalone section pages can introduce an overview, a numbered contribution, a problem, a response, or a lesson.
The user's Japanese labels include `概要` and `取り組み その1`.
Use `課題`, `解決方法`, and `学んだこと` for those roles.
Choose labels that reflect the actual sequence.
Don't turn a request for separate transition pages into small labels on every existing slide.

## Composition

For the user's sparse live-talk style, use a white canvas, centered focal content, strong type, and a consistent reading direction.
Keep titles on one line when requested.
Shorten the title or split the message into successive pages before reducing type below a readable size.
Apply the same alignment to related titles, figures, and captions.
An isolated right-aligned afterthought can disrupt a centered or left-aligned sequence.

Preserve the geometry of a diagram when explaining a change.
Show the original process, then replace or annotate the changed actor on the corresponding path.
For example, a `backmerge` graph can show a human on the relevant arrow, followed by the same graph with the handoff to workflow automation.
If the actor names need a vertical stack, preserve the direction of the handoff.
Keep the original state unaccented when the reveal emphasizes the changed state.

For a spotlight reveal, dim the surrounding diagram and keep full brightness around the changed operation.
Keep the masked area aligned with the same graph coordinates and preserve enough context to recognize the path.
The spotlight is a change cue, not evidence of automation across the entire surrounding process.

Use a real screenshot when it expresses the repetitive task or demonstrates the result.
Crop to the relevant content without changing its meaning or exposing private material.
When the screenshot should blend into a page, sample its background instead of assuming black.
Don't replace a useful image with a decorative flowchart or a redundant sentence.

## Voice and dramatic pages

Preserve approved conversational wording while checking how it sounds in the actual venue.
A professional incident can be vivid without using mocking language, unsupported severity, or an invented internal monologue.
Use the revised wording when the speaker has made the tone more formal.

When the brief asks for Evangelion-style incident pages, use a static pure-black background, white heavy `Mincho` typography, and few words.
Use that treatment consistently for the selected incident pages.
Omit navigation chrome, progress indicators, and decorative callouts on those pages when they compete with the intended emphasis.
Don't apply the treatment to every technical slide or add flashing effects.

GitHub styling remains conditional on the current request.
If the user abandons it, remove the repository header and decorative interface framing while preserving the useful technical diagrams.
A branded theme can't justify boxes, badges, or arrows that express no relationship.

## Progress and timing

For a deck with a progress line, use the line to show relative position.
A prominent marker with the current page number can support questions without repeating a percentage or a wide current/total label.
Position the marker at the filled line's endpoint and check both one-digit and two-digit values.

Derive the denominator from the presented main sequence.
Exclude skipped history and appendix pages.
Count transition slides in navigation.
Budget their speaking time according to the narration rather than giving them the duration of a content slide.
A hidden progress indicator on a dramatic page doesn't remove that page from the sequence.

Recompute every dependent number after reordering.
Keep a separate appendix numbering scheme when the main bar ends before the appendix.
Time the complete spoken manuscript and reserve time for slide changes, pauses, and audience reactions.
A synthetic voice gives a pacing estimate, not a rehearsal result.

## Visual review

Read the deck at presentation scale and inspect the title sequence without narration.
Then review each changed composition with the script to check whether the figure expresses the claimed action or result.
Verify font hierarchy, alignment, margins, connectors, image crops, background matching, and progress markers.

A clipping check can't establish visual clarity.
A screenshot can't establish factual scope.
Use both rendered inspection and comparison with the confirmed script, and rerun the affected check after a fix.
