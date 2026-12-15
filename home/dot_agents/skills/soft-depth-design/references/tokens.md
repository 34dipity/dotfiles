# The sheet's tokens and shadows

These values passed review on 2026-11-18 for one service.
Treat them as a starting palette for a new artifact, and compute every contrast again after any change.

## Tokens

The light scheme and the dark scheme name the same tokens.

```css
:root {
	color-scheme: light dark;
	--ink: #2a2233; /* text, and the fill of the main action */
	--ink-soft: #5d5368; /* hints and dates */
	--on-ink: #ffffff; /* the label on a fill of ink */
	--paper: #ffffff; /* the edge of everything raised, lighter than the base */
	--mist: #f1eff5; /* the base, and the fill of every surface */
	--alert: #b3261e;
	--heart: #ee4b83; /* the one ornament */
	--heart-on-ink: #ff9dbb; /* the ornament on a fill of ink */
	--shade-card: rgb(42 34 51 / 0.13);
	--shade-control: rgb(42 34 51 / 0.17);
	--shade-main: rgb(42 34 51 / 0.36);
	--shade-press: rgb(42 34 51 / 0.22);
	--lip: rgb(42 34 51 / 0.58); /* 3.75 to 1 over the base */
}

@media (prefers-color-scheme: dark) {
	:root {
		--ink: #ece8f2;
		--ink-soft: #b5abc2;
		--on-ink: #1d1a23;
		--paper: #332f3e;
		--mist: #24212b;
		--alert: #ff8f85;
		--heart: #ee4b83;
		--heart-on-ink: #c2255c;
		--shade-card: rgb(0 0 0 / 0.4);
		--shade-control: rgb(0 0 0 / 0.45);
		--shade-main: rgb(0 0 0 / 0.6);
		--shade-press: rgb(0 0 0 / 0.5);
		--lip: rgb(255 255 255 / 0.42);
	}
}
```

## Shadows

Each composite lives on the root element, and every rule names one.

```css
html {
	--raised-card: -8px -8px 18px var(--paper), 8px 8px 20px var(--shade-card);
	--raised-control: -4px -4px 10px var(--paper), 4px 4px 10px var(--shade-control);
	--raised-main: -4px -4px 10px var(--paper), 5px 6px 14px var(--shade-main);
	--sunk-surface: inset 3px 3px 7px var(--shade-control), inset -3px -3px 7px var(--paper);
	--sunk-control: inset 2px 2px 5px var(--shade-press), inset -2px -2px 5px var(--paper);
	/* The lip comes first, so it paints on top. */
	--sunk-field: inset 2px 2px 0 var(--lip), inset 3px 3px 7px var(--shade-control), inset -3px -3px 7px var(--paper);
}

@media (prefers-color-scheme: dark) {
	html {
		--sunk-field: inset -2px -2px 0 var(--lip), inset 3px 3px 7px var(--shade-control), inset -3px -3px 7px var(--paper);
	}
}
```

A card, a tile, a button, a link, and a fold's line take a raised composite.
A text field takes `--sunk-field`, and a well, a hollow for a deletion, and the mark of a tile take `--sunk-surface`.
A pressed control and an open fold take `--sunk-control`.
A refused field takes `inset 0 0 0 3px var(--alert), var(--sunk-surface)`.
The focus takes `outline: 3px solid var(--ink)` with `outline-offset: 3px`.

## Measures

A control is at least 2.7rem tall at a root size of 112.5 percent, which keeps a 48 pixel target.
A control's radius is half its height, and a card's radius is 1.2rem.
The base text is 18 pixels with a line height of 1.75, in the system's own font.

## A burst from transforms alone

A burst confirms an act that deserves a moment, such as a sent note.
Every part rests at no size, so the ornament alone shows to a reader who asked for less motion.
The ring is two discs in one place.
A disc in the accent color grows, and a disc in the base color grows inside it a moment later and thins it away.
Both discs return to no size at the last frame.
A spark is an arm of no size turned to its direction, and the dot at its end travels along the arm, grows, and shrinks to nothing.
The ornament draws in to no size, waits for the ring, and springs back past its size before it settles.
The whole lasts 0.9 seconds, and the parts sit in a box with room on every side, so they cross no text.
