# API contract

## Generation

The server writes its OpenAPI document from the same code that defines its routes, and its own check refuses a stale committed copy.
`openapi-typescript` generates the page's types from that document.

On 2026-12-14, `openapi-typescript` 7.13.0 declared `typescript` `^5.x` as a peer dependency, and [its introduction](https://openapi-ts.dev/introduction) said the project is in maintenance mode.
The generator builds its output with the TypeScript compiler API, and TypeScript 7 doesn't yet expose a stable programmatic API.
Keep the generator in its own workspace package with TypeScript 5, apart from the page's TypeScript 7:

```json
{
  "name": "codegen",
  "private": true,
  "type": "module",
  "dependencies": {
    "openapi-typescript": "7.13.0",
    "typescript": "5.9.3"
  }
}
```

Generate the types and check them for drift from the page package:

```json
{
  "generate": "pnpm --dir codegen exec openapi-typescript ../../api/openapi.json -o ../src/generated/api.d.ts",
  "generate:check": "pnpm --dir codegen exec openapi-typescript ../../api/openapi.json -o ../node_modules/.cache/api.d.ts && cmp src/generated/api.d.ts node_modules/.cache/api.d.ts"
}
```

Revisit the generator when it supports TypeScript 7, or when a maintained generator replaces it.

## Validation

Treat a response as untrusted input until a schema parses it.
Write each Zod schema by hand, and hold it to its generated type with `satisfies`:

```ts
import { z } from "zod";
import type { components } from "./generated/api";

type Schemas = components["schemas"];

export const itemSchema = z.object({
  id: z.string().min(1),
  kind: z.enum(["japanese", "alphanumeric", "mixed"]),
}) satisfies z.ZodType<Schemas["Item"]>;
export type Kind = z.infer<typeof itemSchema>["kind"];
```

`satisfies` accepts a schema whose enumeration lists fewer values than the server's, because a narrower union still fits the wider one.
Hold each enumeration equal in both directions with a type that compiles only for `true`:

```ts
/** True only when both types name the same values. */
export type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
/** Compiles only for `true`, so a value the server adds to an enumeration fails the type check. */
type Holds<T extends true> = T;

export type Enumerations = [Holds<Same<Kind, Schemas["Kind"]>>];
```

## Alternatives

Types that the server's language exports directly, such as Rust types through `ts-rs`, carry the data shapes without the routes and status codes.
A schema library that generates its own types, such as Valibot, still needs the same equality check with the server's types.

## Rejecting fixture

Add a value to one server enumeration and regenerate the document.
`generate:check` must fail on the stale types.
After regeneration, the type check must fail at `Enumerations`.
