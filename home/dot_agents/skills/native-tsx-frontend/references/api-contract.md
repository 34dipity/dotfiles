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
Write each Zod schema by hand, and hold it to its generated type with `satisfies`.
Under `exactOptionalPropertyTypes`, declare an optional field with `.exactOptional()`.
[Zod's optionals section](https://zod.dev/api#optionals) says that `.exactOptional()` accepts an absent key but refuses an explicit `undefined`.
`.optional()` accepts that `undefined`, so the `satisfies` check refuses it:

```ts
import { z } from "zod";
import type { components } from "./generated/api";

type Schemas = components["schemas"];

export const itemSchema = z.object({
  id: z.string().min(1),
  kind: z.enum(["japanese", "alphanumeric", "mixed"]),
  note: z.string().exactOptional(),
}) satisfies z.ZodType<Schemas["Item"]>;
```

`satisfies` still accepts two gaps.
A schema whose enumeration lists fewer values than the server's passes, because a narrower union fits the wider one.
A schema that omits an optional field passes too.
[Zod's objects section](https://zod.dev/api#objects) says that `z.object` strips unrecognized keys from the parsed result, so that field disappears from every response.
Require each object schema to match its generated type exactly.
Map over every name in the document, because a list written by hand misses a type that the server adds:

```ts
/** True only when both types fit each other. */
export type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;
/** True only when both types fit each other and list the same keys. */
export type Exact<A, B> = Same<A, B> extends true ? Same<keyof A, keyof B> : false;

/** What each schema returns, where a name without an entry stays unknown. */
interface Parsed extends Record<keyof Schemas, unknown> {
  Item: z.infer<typeof itemSchema>;
}

/** The names of the server's types that differ from what their schemas return. */
type Drift = {
  [Name in keyof Schemas]: Exact<Parsed[Name], Schemas[Name]> extends true ? never : Name;
}[keyof Schemas];
type None<T extends never> = T;

/** Compiles only without drift, and the error names each type that differs. */
export type Contract = None<Drift>;
```

Give each nested object schema its own entry, because one key comparison covers one level.
On 2026-12-14, a check with TypeScript 7.0.2 and Zod 4.6.7 confirmed that `satisfies` refuses `.optional()` and accepts both gaps.
On 2026-12-26, a check with TypeScript 7.1.2 and Zod 4.6.7 accepted this contract.
It refused an omitted optional field, a narrower enumeration, and a type without a schema.

## Alternatives

Types that the server's language exports directly, such as Rust types through `ts-rs`, carry the data shapes without the routes and status codes.
A schema library that generates its own types, such as Valibot, still needs the same equality check with the server's types.

## Rejecting fixture

Add a value to one server enumeration and regenerate the document.
`generate:check` must fail on the stale types.
After regeneration, the type check must fail at `Contract`.
Remove an optional field from one schema, and the type check must fail at `Contract` too.
Add a type to the document without a schema, and the type check must name it at `Contract`.
