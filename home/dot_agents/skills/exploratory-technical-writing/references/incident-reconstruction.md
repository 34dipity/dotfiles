# Reconstructing an incident from a public report

## Reviewing the argument in every section

Apply the role of each parent heading to all its children and paragraphs, including facts stated without a subheading.
The overview shows the user operation in its normal and impaired states and reports the scale of the loss.
The architecture section introduces the relationships needed to explain the change in that operation.
The failure mechanism traces the first harmful action through to its effects on the user.
Among the contributing factors, explain which conditions allowed the action, increased the number of affected targets, or prolonged the loss.
A counterfactual uses an observed difference or a documented alternative to justify changing a condition and names the first outcome that would change.
In the lessons, trace a change in the reader's judgment back to a detail of the incident.
Check whether a reader outside the field could recognize when the lesson applies and explain why it would change their next decision.
Cut or move an item when its evidence supports a different role.
Review the strength of each inference after the structural and language checks pass.

## Google's postmortem practice

Define the loss in the user's terms and give its unit and population.
Identify the trigger.
Trace the conditions linking the trigger to the loss.
Reconstruct the first harmful change, detection, engagement, containment, and restoration as separate events.
A service response can establish that a particular function failed while another function at the same address continued to work.
Compare the observations that led responders to act with the measurements that would establish recovery for the affected users.
When the source gives two durations, check the endpoints and clock for each interval.
Google distinguishes triggers and contributing causes in its [postmortem analysis](https://sre.google/workbook/postmortem-analysis/) and discusses evidence and specific actions in its [postmortem practice](https://sre.google/workbook/postmortem-culture/).

## Events and causal factors charting

Write dated events as actions by named participants and persistent conditions as properties that held while those actions took place.
For each causal link, identify the object, message, or state change by which the earlier event could produce the later one.
Put competing explanations on different branches and mark conjectures as such.
A timestamp establishes order and can bound an interval even when it says little about the mechanism.
Compare the customers who recovered early, those who remained unaffected, and those who experienced the longest disruption.
The Department of Energy describes the method under Events and Causal Factors Charting in its [Accident Investigation Handbook, volume I](https://www.energy.gov/documents/doe-hdbk-1208-2012vol1pdf).

## Change analysis

Use a documented successful operation as the baseline.
Trace the same operation through the changed system.
Compare who selected the target, which objects the system could change, when the change took effect, and how the operator learned the outcome.
Reconstruct the intermediate rollout state using protections that were active on the incident date.
Compare the reported design with an alternative that meets the stated constraint.
A difference becomes a contributing factor when its effect explains an observed difference in outcome.
The comparison procedure appears under Change Analysis in the [Department of Energy handbook](https://www.energy.gov/documents/doe-hdbk-1208-2012vol1pdf).

## Repeated causal questions

Start with a concrete loss and follow the mechanism upstream by asking why the preceding condition held.
Branch when the first harmful change, propagation, and slow recovery call for different explanations.
For each answer, ask whether removing the condition would block the observed sequence and whether another input could still cause the same class of loss.
Stop when the evidence ends or when independent observations can test the effect of a decision.
A report of incomplete testing explains how a defect escaped a particular check.
To explain the resulting harm, establish how the defect acquired the scope and authority to change the service.
The [guide to repeated causal questions](https://www.cms.gov/Medicare/Provider-Enrollment-and-Certification/QAPI/Downloads/FiveWhys.pdf) discusses recurrence, variable depth, and the value of firsthand knowledge.

## Cause-and-effect diagrams

Use a cause-and-effect diagram during investigation when a plausible first explanation is crowding out others.
Generate candidates across the interface, stored state, deployment, detection, recovery, and operating decisions as appropriate to the case.
For each candidate, name an observation that would distinguish it from a rival.
For example, failures confined to one recovery cohort can test a theory that predicts the same failure for every cohort.
Keep an organizational motive open when the public record establishes a deployment order but gives no account of the approval decision.
Publish the supported mechanisms and any uncertainty that changes a conclusion.
The [guide to cause-and-effect diagrams](https://www.cms.gov/Medicare/Provider-Enrollment-and-Certification/QAPI/Downloads/FishboneRevised.pdf) uses the diagram to generate and organize possible causes.
