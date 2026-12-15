# Excalidraw diagrams for incident reports

Start with Excalidraw's hand-drawn rectangles, arrows, and text in black on white.
Use component names, field names, values, phase names, and short message labels inside the drawing.
Use the article’s language for labels and preserve field names as written in the source.
Put explanatory sentences in the article or its caption.
Include a measurement when it changes the outcome or answers a question about scale.

## System boundaries and configuration

Use nested rectangles to show which environment runs a workload or which repository holds a manifest.
Use an arrow when a component reads, sends, or writes something.
If the question concerns a single field, a short manifest excerpt with the field outlined can carry the explanation.

When two changes interact, give each change a branch and join them where one makes the other take effect.
Name the field at the junction and label the operation that writes its value.
The [replica synchronization scene](../assets/replica-count-on-sync.excalidraw) shows how a workload type and a comparison rule affect the same production field.

## Requests during recovery

Give each participant a lifeline and draw the messages in time order.
When the report describes a retry, show the failure, the retry, the response, and the operation the caller can resume.
Draw each request from its caller and return each response to its recipient.
In the [token request scene](../assets/token-reissuance-before-content-access.excalidraw), the app obtains a token from the login service and presents it to the content service.

## Check the drawing

Trace the failure and the recovery using only the labels and arrowheads.
Use the source to verify each endpoint and changed field.
Both examples follow the incident narrative in [Spotify’s report](https://engineering.atspotify.com/2026/11/september-29-outage-incident-report-what-we-learnt).

Keep the editable `.excalidraw` scene and export a local `.png` file for the article.
Inspect the export at article width to catch crowded labels and ambiguous arrows.
