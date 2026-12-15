# Configuration

## Compiler

Set these options in `tsconfig.json`, and keep `noEmit`, because Vite builds the script:

```json
{
  "compilerOptions": {
    "target": "ES2024",
    "lib": ["ES2024", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "moduleResolution": "Bundler",
    "jsx": "react-jsx",
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitReturns": true,
    "noImplicitOverride": true,
    "noFallthroughCasesInSwitch": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noPropertyAccessFromIndexSignature": true,
    "verbatimModuleSyntax": true,
    "erasableSyntaxOnly": true,
    "skipLibCheck": true,
    "noEmit": true,
    "types": ["vite/client", "node", "@vitest/browser-playwright"]
  },
  "include": ["src", "test", "e2e", "vite.config.ts", "playwright.config.ts"]
}
```

`erasableSyntaxOnly` refuses enums, namespaces, and parameter properties, so every file stays plain JavaScript once the types go.
`include` lists the tests and the configuration files, so the type check covers them too.
The flags beyond `strict` are personal policy, not a TypeScript recommendation.

## Automatic memoization

Enable the compiler with `react({ compiler: true })` in `vite.config.ts`.
The [plugin's README](https://github.com/vitejs/vite-plugin-react/tree/main/packages/plugin-react#react-compiler) marks native React Compiler support as experimental.
The README also requires `oxc-transform-react` as an optional peer dependency, so install it with an exact version.
The [Oxc announcement](https://oxc.rs/blog/2026-08-18-react-compiler-support) says that its default options stay aligned with Babel React Compiler v1.
Switch to the README's Babel preset if the native compiler changes a component's behavior.

## Lint

Biome formats and lints, and `biome check --error-on-warnings` fails on a formatter finding too.
Run `biome format --write` after a scripted edit, before the lint.

oxlint adds type-aware rules through tsgolint.
Run `oxlint --type-aware --type-check --deny-warnings` over the sources and the tests.
The [type-aware linting guide](https://oxc.rs/docs/guide/usage/linter/type-aware.html) says that `--type-check` reports type errors only in files that oxlint lints, so keep `tsc --noEmit` for the whole project.
Enable the `typescript`, `react`, `jsx-a11y`, and `import` plugins, and deny the `correctness` and `suspicious` categories.
Personal policy also denies `no-console`, `typescript/no-explicit-any`, and the five `typescript/no-unsafe-*` rules.
It denies `typescript/no-floating-promises`, `typescript/no-misused-promises`, `typescript/no-non-null-assertion`, and `typescript/explicit-module-boundary-types`.
It sets `typescript/consistent-type-assertions` to `assertionStyle: "never"`.

Turn `react/react-in-jsx-scope` off, because the automatic runtime that `jsx: react-jsx` selects needs no `React` in scope.
Ignore the generated types and the build output.

## Tests

[Vitest browser mode](https://vitest.dev/guide/browser/) runs component tests in a real browser through the `playwright()` provider from `@vitest/browser-playwright`.
Run it headless with Chromium, and dispatch real keyboard and composition events.

A plain `vitest run` doesn't check `expectTypeOf` assertions.
The [type testing guide](https://vitest.dev/guide/testing-types) documents a separate `--typecheck` mode.
The observed project checked type tests with `tsc --noEmit` and `oxlint --type-check` instead, and Vitest's typecheck mode with TypeScript 7 stays untested.

Pass a random source to the pure function that makes a random choice, so a test fixes the choice, and let the component supply `Math.random`.

Run Playwright page tests on the built page that the server serves.
Scan each page with `@axe-core/playwright` after `page.emulateMedia({ colorScheme })` for both schemes, and expect no violations.

## Routes

Register the router through TanStack Router's `Register` interface, so every `Link` and `navigate` call checks its path.
Set `basepath` when the server serves the page under a path.

An observed fix, not a documented rule: a `Link to="/"` failed the type check with `Type '"/"' is not assignable to type '"." | ".."'` until the router had an index route for `/`.
Add the index route in the same change as the first link to it.

## Packages

Use a pnpm workspace with exact versions, the `packageManager` field, and an `engines` floor for Node.
`pnpm add` at a workspace root refuses to run without `-w`, as [the pnpm add reference](https://pnpm.io/cli/add) describes.
Deny package build scripts that the page doesn't need with `allowBuilds`.
Pin Node and pnpm in `mise.toml`, and let Renovate propose every update.

## Versions observed on 2026-12-14

These versions passed every gate together on that date.
Check the registry and Renovate before reusing them, because they change.
The generator package pinned `openapi-typescript` 7.13.0 with `typescript` 5.9.3, and mise pinned Node 26.15.0 and pnpm 12.29.0.

```json
{
  "dependencies": {
    "@tanstack/react-query": "5.108.7",
    "@tanstack/react-router": "1.171.0",
    "react": "19.3.1",
    "react-dom": "19.3.1",
    "zod": "4.6.7"
  },
  "devDependencies": {
    "@axe-core/playwright": "4.14.1",
    "@biomejs/biome": "2.6.11",
    "@playwright/test": "1.66.0",
    "@types/node": "26.6.12",
    "@types/react": "19.3.3",
    "@types/react-dom": "19.3.0",
    "@vitejs/plugin-react": "6.3.1",
    "@vitest/browser-playwright": "5.1.2",
    "oxc-transform-react": "0.156.0",
    "oxlint": "1.97.0",
    "oxlint-tsgolint": "7.0.2009",
    "typescript": "7.0.2",
    "vite": "8.4.2",
    "vitest": "5.1.2"
  }
}
```
