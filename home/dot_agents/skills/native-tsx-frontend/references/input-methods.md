# Input methods

## Sources

[UI Events, Key Events During Composition](https://w3c.github.io/uievents/#events-composition-key-events) requires `keydown` and `keyup` during a composition session, with `isComposing` set to true.
[`isComposing`](https://w3c.github.io/uievents/#dom-keyboardevent-iscomposing) is true after a `compositionstart` event and before the corresponding `compositionend` event.
The legacy [`keyCode` rules](https://w3c.github.io/uievents/#determine-keydown-keyup-keyCode) return 229 for a `keydown` while an input method processes the key.

## Rule

Treat an Enter as the input method's when its `isComposing` is true, when the page's own composition flag holds, or when its `keyCode` is 229.
The page's flag turns on at `compositionstart` and off at `compositionend`.
The confirming Enter can arrive at the edge of the composition session, so one signal alone can miss it.
Call `preventDefault` only for an Enter that the page handles, so the input method keeps every other key.

```ts
const PROCESS_KEY_CODE = 229;

onKeyDown(event: KeyboardEvent): void {
  if (event.key !== "Enter") return;
  // An input method confirms its conversion with this Enter, so it must not submit.
  if (event.isComposing || this.#composing || event.keyCode === PROCESS_KEY_CODE) return;
  event.preventDefault();
  this.#submit();
}
```

## Tests

Dispatch an Enter with each signal alone in a Vitest browser test, and expect no submission.
Dispatch an Enter with `keyCode` 229 right after `compositionend`, and expect no submission.
Dispatch a plain Enter after `compositionend`, and expect one submission with its default action prevented.
The browser tests synthesize the events, so they don't prove each browser's real ordering.
Try a real Japanese input method in each target browser before release.
