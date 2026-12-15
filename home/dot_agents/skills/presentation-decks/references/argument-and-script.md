# Argument and manuscript

## Claim hierarchy

Start from the conclusion the talk should establish.
Each main contribution should answer the same organizing question, such as which development tasks improved.
Put a technique or example under the contribution it supports.
An automation project, a testing method, and a general value are different semantic roles even when their labels have matching grammar.

Use concrete names at each level.
A contribution may be development automation, with `backmerge` as the specific operation and pull request creation and merge as the implemented actions.
Avoid replacing those objects with generic summaries that require the audience to guess the subject.

The script should explain why the problem matters, what action addresses it, and what the observed result supports.
Keep a lesson tied to the event that produced it.
For example, a workflow that starts despite a planned stop can support a lesson about communicating activation plans and checking the stop procedure.
The event doesn't establish every possible principle of operations.

## Sentence connections

Identify the relationship between statements before choosing a transition word.
Support, cause, condition, contrast, example, and sequence require different explanations.
Name the shared object or intermediate operation when a connective leaves the link unclear.
Numbering establishes order.
It doesn't establish a reason for that order.

[Harvard's transition guidance](https://writingcenter.fas.harvard.edu/transitions), especially its discussion of familiar information and causal transitions, supports making the connection explicit.
Use the guidance to review the actual reasoning rather than impose a conjunction on every sentence.

A useful transition can carry an operation into a different use case.
For example, end-to-end checks used for predeployment verification can introduce a separate effort to improve service monitoring through end-to-end tests.
State the change of purpose so the audience doesn't confuse the two environments.

## Scope and evidence

Name the actual automation boundary.
Creating a pull request, merging it, investigating a failure, and fixing the failure are different outcomes.
Explain a human stop for a business decision as a decision boundary.
Calling the stop an abandoned edge case changes the meaning of the work.

Keep a quality check separate from a required merge gate.
Keep an operational deployment separate from measured improvements in reliability or workload.
When a rate matters, identify the denominator and distinguish percentage points from relative percentage change.
Don't fill an unknown measurement with a plausible number.

Respect the speaker's account of the project's origin.
A common AI execution foundation may begin with code repairs and later support investigations.
The presentation can introduce the investigation use case first, but it must not claim that investigation motivated the original implementation unless the evidence says so.

## Depth and incident selection

Introduce an unfamiliar method through the task it serves.
A testing story can begin with whether tests catch defects, continue with measuring detection and repairing omissions, and then name Mutation Testing.
Don't treat the method's unfamiliarity as an implementation failure.

If the speaker reserves difficulties for questions, keep the main passage brief and place the concrete constraints and responses in the appendix.
Preserve enough information to understand the purpose and outcome.
Keep distinct techniques distinct rather than relabeling an adaptation as fuzzing or fault injection without support.

Use a recurring problem, response, incident, and lesson pattern only where the facts supply those roles.
A foundation adopted for distinct uses can proceed from problem to implementation to applications and lesson.
Professional incident copy names what happened and its consequence.
It shouldn't trivialize the event or inflate its impact.

## Comparing manuscript revisions

When the user requests full versions for comparison, retrieve available drafts and version history before reconstructing text.
Keep recovered drafts distinct from reconstructions based on conversation.
Label the distinguishing emphasis and known date or ordering, and explain material differences in structure, detail, tone, or factual scope.

Preserve the current approved manuscript and earlier recoverable drafts.
Put comparisons in the requested notebook or document system with links to the current script.
Store the full text when requested rather than returning brief summaries of each approach.
Use stable descriptive paths and the user's requested historical labels.

## Review scenarios

For a request to give a short explanation of an unfamiliar testing method, the resulting script should establish the monitoring goal and detection problem before naming the method.
Implementation details belong in the requested question material.
The talk should still state what the speaker introduced and what remains unmeasured.

For a correction that automation includes merge, inspect every affected claim and diagram for a remaining pull-request-only description.
For a correction that human approval concerns business semantics, preserve that reason instead of replacing it with technical failure or low benefit.

For a platform originally built for one use and later adopted for three, preserve the origin, show the shared mechanism, and report each use's confirmed status.
A missing incident shouldn't generate a fictional event.
These scenarios test meaning and scope.
Matching a preferred phrase doesn't establish success.
