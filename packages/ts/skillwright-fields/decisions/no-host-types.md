# No host types

Accepted 2026-12-19.

## Decision

Nothing in this package imports a generated wire type or a framework.
`SkillArgument` is declared here, with the shape of
`agent_adapt::model::Argument`.

## Why

An app that generates its own types from the Rust model gets a structurally
identical type. TypeScript assigns it to `SkillArgument` with no cast, so the
app passes its own type in and this package depends on nothing.

## Options rejected

- Import the generated types from the app. Every consumer would need that app.
- Depend on `@osdlc/tradecraft-wasm` for the types. It would pull a wasm
  build into a package of pure functions.

## Consequences

- No dependencies, no DOM, no framework.
- If the Rust `Argument` model gains a field, `SkillArgument` changes with it,
  and the shared vectors in `field-parity.json` should cover it.

## Reopen if

A second model type is needed that cannot be declared structurally.
