---
name: exploratory-technical-writing
description: >-
  Write or revise an exploratory technical article, including one that reads a published incident report.
  Use incident analysis methods to explain technical and organizational causes, test counterfactuals, and assess corrective actions.
  Use when editing a writer's draft, choosing subtitles and section headings, or removing prose that defends editorial choices in text and figures.
---

# Exploratory technical writing

Apply [editorial assurance](../editorial-assurance/SKILL.md) throughout drafting and proofreading.
Use the writer's existing title and opening to establish the level of abstraction, and preserve their voice.
A writer can supply questions to start an investigation while leaving the article open to discoveries.
Treat those questions as research leads, and let the source material and the writer's observations shape the article.
A finding belongs in the section where it arises.
Elevate it into the purpose of the whole piece only when the writer chooses it.
Use the length requested for the current article, and leave an earlier assignment's target with its original brief.
For a concise article, use the expository prose profile and remove repeated explanations.
When the writer asks for an epigraph, choose one whose question the article takes up.
Preserve the writer's removal of an epigraph.

## Titles and terminology

Keep an established title at its original level of abstraction.
A subtitle introduces the case, and a section heading names the topic the reader is about to enter.
Read the title, subtitle, and first paragraph together to check that each contributes something distinct.
Read every heading under its parent and then in the full outline.
For every section, subsection, and list item, identify the question inherited from its parent and the finding supported by the text.
Keep an item when removing it loses an explanation of the loss, mechanism, exposure, recovery, or a decision derived from them.
Move a response that limited harm to the incident overview or recovery account.
Include it among contributing factors only when a specific property of the response demonstrably enabled or prolonged harm.
Read the findings in order and check that the conclusion follows from the earlier sections.
For an article about an incident, a subtitle can identify the service and date while the recovery interval belongs in the account of restoration.

Introduce a technical term at the point of use.
In Japanese, put a defined term inside Japanese quotation marks.
Use quotation marks for established terms and actual quotations.
Describe sets, states, and imagined examples in ordinary prose.
Give the source spelling beside a Japanese rendering or abbreviation on first use.
Use a specification's own verbs when the distinction between operations matters.
For each operation, name the actor, the object it changes, and the system where the change takes effect.
Carry the same names into recovery steps and figure labels.
Define each necessary concept in plain language on first use, including concepts used in figure labels.
Try the passage with the term removed.
Keep a term when its removal would obscure a later relationship or observation.
When two names introduce a single participant and the passage needs only its role, name the participant by what it does.

## Reasoning from a report

For a causal investigation, use [incident reconstruction](references/incident-reconstruction.md) to compare the observed incident with normal operation and develop competing explanations.
Follow the investigation steps in [incident controls](references/incident-controls.md).
Reconstruct what made the decision reasonable with the information and protections available at the time.
Use a method when it distinguishes between plausible explanations.
Use the methods while investigating, and keep their names, credits, and citations in the working notes.
Publish the case evidence and conclusions in the text, diagrams, and footnotes.
Explain the method itself when the writer requests an article about the method.
When an explanation ends at careful implementation or more testing, trace the failed decision to the authority it exercised and the condition that allowed the next harmful change.

Trace each inference from an observed fact through the steps needed to reach the conclusion.
Quote the primary source when its exact wording supports a material inference.
Present a passage from a linked source as a block quotation, with a linked attribution directly below it.
Explain its significance in the surrounding prose.
When a claim depends on published code, quote the decisive lines in a fenced block with the language tag.
Keep separate excerpts in separate blocks and identify the source beside them.
Explain the input, condition, or outcome that readers can establish from the excerpt.
Introduce the operational need before the implementation choice, and the relevant interface contract before its failure.
At each transition, explain why the next action followed and what changed for the next participant or the user.
Trace how people selected the records for each manual operation and how the automated procedure selects them.
Check whether a mistaken change also removes the data or access needed to reverse it.
Keep a published reason, an observable implementation mismatch, and the order of deployment distinct.
Attribute motives to people when the evidence supports them.
For software, describe the input, the condition evaluated, the result returned, and the resulting change to stored data.
Replace statements about a program believing or understanding something with the behavior visible in the code.
Attribute a documented design reason to the source.
For an inferred motive, identify the constraint, explain its effect on the design, and test a plausible alternative.
When two designs meet the same constraint, identify the choice that changed the outcome.
Anchor each counterfactual to a documented transition or a proposed control.
Describe the effect on the service through an operation already familiar to the reader.
Keep instructions for conducting the thought experiment in the working notes.
Explain why the outcome could change at that point, and keep the observed input or the control's measurement fixed while varying one condition.
Ask whether a correct outcome and an incorrect outcome can produce the same observation.
Identify the independent information that would distinguish the outcomes.
When recommending a corrective action, link it to the observed failure, and state who can take it and how they can tell it worked.
Look for a moment when a reader in a different line of work might reasonably make the same judgment.
Try the insight in a familiar situation, and check whether the same evidence would give the reader the same reason to act.
A reflection can end with what the writer would notice, ask, or do differently when that situation recurs.
Keep the evidence in the incident under study unless the brief calls for a comparison across incidents.
Distinguish the organization's evaluation of a control from the conclusions its observations support.
Use the technical terms for the operation, observation, and result.
Replace casual paraphrases and unnecessary metaphors with direct descriptions.

## Editorial asides

Delete every passage that justifies the writer's editorial choices to the reader.
Look in introductions, parentheses, figure captions, diagram labels, footnotes, and conclusions.
Apply the same test to affirmative phrasing and to declarations about what the writer omitted.
Read the passage with the sentence removed, and name the fact, behavior, or relationship the reader loses.
Leave the sentence out when its entire contribution is to defend a choice of scope, simplification, wording, or depiction.
When the reader needs a condition, state the condition itself.
Delete rhetorical negation, including an affirmative rewrite that would merely rebut a proposition the reader never needed.
Keep factual negation when a missing route, absent request, unavailable control, or failed action explains an outcome.

When arrows carry different things, name what each carries.
For example, one arrow might carry a configuration update and another a user's request.
Distinguish the documented path from a possible path, and attribute the observation.
If one function failed while another kept working, report both observations.

## Proofread the article

Compare the final title, subtitle, lead, and conclusion with the writer's draft and brief.
Trace each retained term to the sentence or figure that needs it.
Read the figure labels and captions in place, then apply the deletion test throughout the article.
Review the meaning even when a sentence passes spelling and style checks.
Use the manuscript project's checked save command or its commit hook as the writing entry point.

Draw and export figures as [diagram explanations](../diagram-explanations/SKILL.md) describes.
For difficult definitions, draw small independent figures that show the range, direction, or state change.
Give each figure one relationship and the fewest labels needed to interpret it independently.
For an incident, put a paired normal and impaired diagram inside the overview, before the next top-level section.
Align the same participants in both views, and show the changed connection, state, or observable outcome.
A diagram in a later section serves the later argument.
Use diagrams to show the system the reader needs to reason about at each stage of the incident.
Name the actual devices, services, or networks, and connect them in communication order.
For a reciprocal exchange, give each direction its own arrow and identify the object it carries.
When the text relies on an alternate path, show that path and the resulting direction of traffic in place.
Show system boundaries, and distinguish a configuration update from the traffic it affects.
Keep the same address or record visible in comparable views.
Use actual system participants for the architecture, and reserve invented examples for a specific inference.
Keep counts and timestamps in prose when they add no structural relationship.
Follow each arrow to verify that its endpoints, direction, and label express the operation described in the text.
When the writer supplies a screenshot for reference, create an editable drawing if the brief calls for a redraw.
Check the exported figure with the surrounding text hidden, and inspect the Japanese and Latin lettering.

## Publish on request

When the writer requests publication, compare the saved draft with the manuscript.
Fetch each figure and attachment from the links a reader would use.
Schedule the post with an explicit UTC offset for the requested local time.
Verify the saved status and publication time through the publishing system's own record.
