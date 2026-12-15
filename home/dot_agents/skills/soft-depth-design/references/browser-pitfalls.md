# Pitfalls met in a browser

Read this page when the look carries inline scripts, hidden controls, or state that changes behind a page.
Each pitfall passed the tests of the time and failed in a browser on 2026-11-18 or 2026-11-19.

## In the page

A rule for `[hidden]` loses to a class that sets `display`, so declare it after every such rule and prove it in a browser without scripts.
Two classic scripts of one page share every name declared outside a block, so close each inline script into a block.
A script that removes the control under the focus drops the focus, so move the focus to what took the control's place.
Each engine draws a `select` of its own, and WebKit kept one 24 CSS pixels high under a rule that asked for 48.
Set `appearance: none` on it, so the hollow and the size of every field hold, and lay an icon over its end to say that it opens.

## On the way back

A page that a browser restores from its back/forward cache shows stale state despite `no-store`.
Check the way back in the installed browser with that cache on, because a test browser may run with it off.
A browser goes back to the answer of a post by sending the form again, and shows an error of its own in the page's place.
A reader meets that error after mending a refused form on the page that refused it, sending it, and going back.
On a page that answers a post, call `history.replaceState(history.state, "", location.href)` when a form of the page goes out.
The way back then asks for the page's address anew, which held in Chromium, Firefox, and WebKit under Playwright 1.65.
The same call at load made a reload in Chromium and Firefox drop what the reader had typed, so wait for the `submit` event in its capture phase.

## In the browser tests

Playwright closes the one context it opens for a test, and leaves every context the test opened until the worker ends.
WebKit slowed with each context left open until late tests ran past their time, so close them in a fixture that every test uses.
Playwright's search by text skips what a `noscript` element holds, so find such a line by its place.
Safari on a Mac keeps links out of Tab's path by default, so a keyboard test presses Option with Tab there.
Run every functional test once with motion on, because a suite that asks for reduced motion never meets a view transition.
Break each inline script once and watch a browser test fail, because a test of a script can pass without the script.
An audit that names the kinds of control it measures misses a kind the page gains later, so add the kind with its first control.
Measure a control's size and depth in every engine, because one engine's audit passes what another engine draws smaller.
A feature behind a switch that ships off never meets a browser test, so start a second server with the switch on for its tests.
Keep every other test on the server as it ships, and let a stand-in answer for any service the feature calls.
A dev server that listens on the name `localhost` binds the IPv6 loopback alone on Linux, where Node's `fetch` then finds nobody.
Bind the server to `127.0.0.1`, which a browser and Node both reach under the name `localhost`.
Run the suite once in a Linux container before its first hosted run, because a Mac hides both the binding and a slow disk.
Give an audit that walks many states the longer limit, since a busy machine doubles its time.
