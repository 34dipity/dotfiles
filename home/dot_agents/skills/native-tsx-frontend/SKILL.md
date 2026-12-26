---
name: native-tsx-frontend
description: >-
  Build a browser front end whose every component the native TypeScript 7 compiler checks, with React and React Compiler, Vite, Biome, type-aware oxlint, Vitest browser mode, Playwright, TanStack Router and Query, and Zod schemas held to the server's OpenAPI types.
  Use when starting or changing a web front end, choosing its framework or tooling, adding charts or in-browser SQL, or typing its calls to a server; the design skills decide its look.
---

# Front ends that TypeScript 7 checks alone

The [TypeScript 7.0 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/) says that TypeScript 7 doesn't yet expose a stable programmatic API.
Tools such as Volar embed TypeScript in their own compilers and language services, so they can only rely on TypeScript 6.0 for now.
Projects with Vue, Astro, Svelte, and similar template languages stay on TypeScript 6.0 as a result.
Write every component as a TypeScript file with JSX, so the native compiler checks the whole page without a plugin.

## Decision

Use React with React Compiler for new front ends.
Solid also writes components as TypeScript files, but its own JSX compiler stays untested with this toolchain.
Choose Solid only after its type check, build, and tests pass with TypeScript 7.
Revisit the decision when TypeScript 7 exposes a stable programmatic API, because template-language tools and code generators could then adopt it.

## Stack

Write components in React, and let React Compiler memoize them through `@vitejs/plugin-react`.
Check types with TypeScript 7 in strict mode, and run `tsc --noEmit` before every Vite build.
Format and lint with Biome, and add type-aware rules with `oxlint --type-aware --type-check`.
Test components in a real browser with Vitest browser mode and its Playwright provider, and test pages with Playwright and axe.
Route with the typed routes of TanStack Router, and keep server state in TanStack Query.
Parse every response with a Zod schema held to the types generated from the server's OpenAPI document.
Pin Node and pnpm with mise and every package to an exact version with the pnpm lockfile, and let Renovate propose updates.

Read [configuration](references/configuration.md) for the compiler flags, lint rules, test setup, observed versions, and pitfalls.

## Contract with the server

The server owns the API and writes its OpenAPI document, and a server check refuses a stale committed copy.
Generate the page's types from the document, and refuse drift by comparing a fresh generation with the committed file.
Validate every response with a Zod schema that `satisfies` its generated type.
Also require the compiler to find the parsed type and the generated type identical in each nested object and each union branch.
A value or a type the server adds, or an optional field the schema omits, then fails the type check.
Read [the API contract](references/api-contract.md) for the pattern and the generator's TypeScript constraint.

## Input methods

A Japanese or Chinese input method confirms a conversion with Enter.
Never act on an Enter that belongs to a composition.
Read [input methods](references/input-methods.md) for the three signals to check, the sources, and the tests.

## Heavy views

Load a chart library or an in-browser database only on the routes that use it.
Split each such route with TanStack Router's [`lazyRouteComponent`](https://tanstack.com/router/latest/docs/api/router/lazyRouteComponentFunction), so the entry page never fetches the library.
Put a table of the same values beside every chart, as its [long description](https://www.w3.org/WAI/tutorials/images/complex/).
Serve an in-browser engine and every extension it loads from the page's own origin, and seal the engine once it holds the data.
Read [heavy views](references/heavy-views.md) for Observable Plot in React, a sealed DuckDB-Wasm, and the test that proves the split.

## Serving

Serve the built files from the same origin as the API.
Answer an unknown API path with a 404 error, never with the page.
Serve hashed assets with an immutable cache, the HTML entry with `no-cache`, and every file with `nosniff`.
When the server embeds the built files, hand each response the embedded bytes instead of a copy, as [heavy views](references/heavy-views.md#large-embedded-files) shows for rust-embed.

## Gates

One project command runs every gate before a push, and CI runs the same command.
It runs the format check, both linters, and the type check, and then the drift checks of the OpenAPI document and the generated types.
It runs component tests in a real browser and page tests with axe in the light and dark schemes.
A page test records every request and refuses a heavy library's file on a page that doesn't use it and any request to another origin.
It ends with the dependency audit and the secret scan.

Prove that each gate rejects a planted defect.
For example, a value added to a server enumeration must fail the drift check, and after regeneration, the type check.
React DOM defines `react.memo_cache_sentinel` once, so its presence alone proves nothing.
Confirm that a component in the built script compares a cache slot with the sentinel or with a dependency value, which shows that React Compiler ran.

## Related skills

`type-contracts` and `verification-tools` require the checks, and this skill names them for a TypeScript page.
`monochrome-design` sets the default look, and an explicit design choice for one artifact replaces it.
`source-bound-interface-design` grounds structure, controls, accessibility, and copy.
`renovate` and `mise` keep the pins current.
