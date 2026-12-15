# Slide editor operations

## Inspect the existing deck

Use the available integration's documented Slides API and inspect its capabilities before editing.
The design-file metadata reader doesn't serve Slides files.
Read slide identities, row order, skip state, text, and speaker notes through the slide editor API.
Inspect screenshots when a diagram, crop, or layout determines the meaning.
Keep broad inventories small and read detailed properties for selected nodes.

Use stable slide IDs to associate content and notes.
A repeated title can identify both the original process and its automated successor, so title text alone isn't a unique key.
Preserve existing screenshots, figures, and editable nodes that still express the message.

## Edit text and layout

Load each text node's current fonts before changing characters, size, layout, or parentage.
Use the node's actual font segments rather than assuming the deck's default font covers every node.
Append a created or cloned node to its intended parent before setting its final coordinates.

Use auto layout for related children and explicit canvas coordinates for their container.
Editing observed on 2026-11-09 exposed a position change.
Switching a centered text node to `WIDTH_AND_HEIGHT` altered its horizontal position.
After the final resize, explicitly restore or recompute the intended position and verify the actual bounds.
Check for that failure in the current integration before assuming that the observation applies to another client.

Clone an existing composition when successive slides explain a localized change.
Keep the graph geometry stable and change the affected actor, operation, or highlight.
Use editable masks or overlays for a spotlight effect when they can preserve the source diagram.
Check that the bright region and overlay share the diagram's coordinate system.

## Order, progress, and links

Read rows from the slide grid and rename a section through its row node.
Pass the complete slide collection to the grid setter.
The collection includes appendix pages and skipped history slides.
Apply the grid in one call and verify it in a separate call because an immediate read can return the earlier order.
When cloning and reordering, confirm the new nodes exist before setting the complete grid.

Keep page numbers in a reusable component text property, whether the current design uses a header or a progress marker.
Update numbers, progress widths, and marker positions in one pass from the confirmed main sequence.
Preserve the current design's exclusions for dramatic or image pages.
Give actual navigation elements node hyperlinks to their intended slides.
After retiring a slide, check inbound links and redirect a link to an active counterpart when appropriate.

Keep superseded slides in a named skipped section.
Preserving historical content doesn't require presenting it or including it in the progress denominator.
Verify ordering and visibility after every structural change.

## Video loops

The Figma MCP asset upload observed on 2026-12-11 accepted raster images and SVG but not video.
Its script input accepted at most 50,000 characters, which rules out embedding video bytes in a script.
Create the target rectangle at its final geometry and upload a poster frame as its image fill.
Ask the user to add the video file in the editor.
[Figma's Slides media help](https://help.figma.com/hc/en-us/articles/25427361244183-Add-images-and-videos-to-slides) documents the "Image/video" toolbar picker and how a selected object with a fill takes the file as its new fill.
The same page lists the accepted video formats and requires a paid plan for video uploads.
Afterward, read the fills back and confirm the `VIDEO` paint on the intended node.
On 2026-12-11, assigning a fill array that contained the existing `VIDEO` paint failed with an error that names video fills as unsupported.
A script also can't add a poster `IMAGE` paint beneath a video that the user inserted.
A screenshot shows only a still frame, so check autoplay and looping in presentation mode.

When generating a seamless loop, make every animation period divide the loop length.
Test that frame `n` and frame `n` plus one loop render identically.

## Manuscript synchronization

Write each complete current manuscript passage to its slide's speaker notes.
Preserve all sentences and paragraphs when extracting passages from Markdown.
An observed extraction used an end-of-line anchor with matching across lines.
The extraction reported success but captured only the first line of each passage.
Parse explicit heading boundaries or use a Markdown parser, and compare the complete extracted passage with the source.
Duplicate headings require an identity or positional association.

After a substantive update, read notes back and compare them with the saved manuscript.
Check that preexisting introductions, conditions, demonstrations, and thanks survived an edit that targeted another section.
Character counts and spoken duration can reveal accidental truncation, but equality of the actual passages is the decisive synchronization check.

## Verification and recovery

Return the created or changed node IDs and the relevant positions from each edit.
Inspect effective visibility through the ancestor chain before treating a hidden descendant as projected content.
Check text bounds relative to the slide and inspect titles for unintended line breaks after resizing.

Match every returned screenshot to the requested slide ID.
An observed integration response returned five images despite more screenshot requests.
Use batches within the current limit and inspect the returned count instead of assuming every requested image arrived.
Keep large inventories and detailed property reads separate to avoid silent output truncation.

Read the canvas before retrying a failed mutation that might have changed some nodes.
After a layout fix, capture the affected composition once and use the passing result as its visual check.
Complete the final order and notes comparison before reporting the deck and manuscript as synchronized.
