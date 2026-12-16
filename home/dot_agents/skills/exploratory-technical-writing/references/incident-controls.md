# Testing causal explanations and operational controls

## Barrier analysis

James Reason's [Swiss cheese model](https://pubmed.ncbi.nlm.nih.gov/10720363/) traces how gaps in successive defenses can expose a system to a hazard.
Choose a specific transition from a hazard to a loss and identify the control meant to interrupt it.
Distinguish prevention of the first bad action, interruption of later actions, and recovery after harm.
Identify the observation available to the control and the action it could stop.
Establish whether the control operated on the incident date and what it actually did.
Reconstruct the period when the new operation ran with the previous deployment and recovery mechanisms.
Link each missed opportunity to the specific action still possible afterward.
Explain which controls could prevent the first incorrect write, limit its spread, or shorten restoration.
Date a later rollout and keep the claim within the products and capabilities the source identifies.
Two checks that trust the same input can agree when that input is wrong.
A human intervention that limited further loss is evidence of a functioning control even when earlier controls missed the defect.
For deployment, identify the unit exposed to a failure and the observation required before the next unit becomes eligible.
Google's [canary release guidance](https://sre.google/workbook/canarying-releases/) connects limited exposure to an evaluation that governs further rollout.
The [Department of Energy handbook](https://www.energy.gov/documents/doe-hdbk-1208-2012vol1pdf) distinguishes preventive and mitigating barriers and asks how each barrier performed.

## Failure combinations in a fault tree

Define the top event precisely enough to test it for one object or user.
Work backward from the event and distinguish conditions that must coincide from alternative ways the same event could occur.
For each proposed combination, remove one condition at a time and check whether the modeled path still produces the loss.
Separate a failing public operation from a particular underlying failure mode.
For example, successful connections followed by service errors belong on a different branch from connection failures.
Treat a cut set as minimal relative to the modeled tree.
The model can list the paths consistent with its assumptions.
Historical coverage depends on what the sources document.
Use probabilities only when the data and dependence assumptions support them.
Sections 4 and 6 describe gate construction and qualitative analysis in the [Fault Tree Handbook with Aerospace Applications](https://s3vi.ndc.nasa.gov/ssri-kb/static/resources/Fault%20Tree%20Handbook_NASA.pdf).

## Control and feedback

The Systems-Theoretic Accident Model and Processes (STAMP) explains losses through control and feedback across a system.
Causal Analysis based on System Theory (CAST) applies the model retrospectively to an actual loss.
Use both when the report names the people, teams, or programs that controlled the system.
Nancy Leveson introduces the model in [Engineering a Safer World](https://mitpress.mit.edu/9780262016629/engineering-a-safer-world/).

Start with the loss and the constraint that should have kept the system safe.
Identify the controller, its understanding of the state, the action it issued, the controlled process, and the feedback about the result.
Trace a command through each layer until it reaches the affected user.
Distinguish confirmation of delivery from evidence that the action was appropriate for the particular target.
Examine how an individually reasonable design choice interacted with other parts of the system and with a protection still under development.
Include coordination, changing responsibilities, and operating pressures when records or interviews substantiate them.
Reconstruct the part of the control structure visible in public records.
Distinguish a documented reason for a decision from an inference about the design's consequences.
Identify controls already in service, controls in development, and the signal that actually prompted intervention.
Check which loss each action could prevent, contain, or reverse.
Use contrasting observed outcomes to test the explanation where available.
Leveson describes the procedure in section 4 of [her handbook](https://www.mit.stamp-institute.com/get_file4.php?name=CAST_Handbook.pdf).

## Counterfactuals and independent cases

Derive a counterfactual from an observed transition or a named corrective action.
Keep the failing input fixed and change a single downstream decision, or hold a proposed measurement fixed and substitute an incorrect target.
Name the first observable outcome that would differ and the harm that would still be possible.
Compare customers who recovered after an intervention with customers who needed further repairs.
For proposed recovery, trace the repair through its own dependencies and identify a trustworthy copy of the state required to restore service.
Distinguish a database backup used in reconstruction from a known working configuration ready for deployment.

Use other organizations' postmortems as comparison material when the writer requests a cross-case investigation.
Prefer an independently documented case with a different trigger or operator.
Identify both the shared mechanism and a material difference that sets a limit on the lesson.
Connect a design decision to the failure it must contain and the unit at risk.
Name an observation that would disprove the claimed protection.
For each follow-up, distinguish the organization's planned action, evidence of installation, and a demonstrated result in the specific failure scenario.
