# D-COMG: One marketplace model, translated per harness

Accepted 2026-11-04. [Review](../parley/discuss-architecture.json).

## Decision

`build` and `check` run one pipeline: **load** the vault into a marketplace
model, **validate** it, **translate** it once per harness into a file tree,
and **emit** the files, or diff them for `check`.

- The model is an in-memory object graph.
- It is a public API: the wasm export `loadMarketplace` returns a narrow view
  of it.
- Other tools read the model through one document, `MarketplaceModel`, with a
  `schema_version`. `skillwright model` prints it and the wasm export
  `loadModel` returns it. Added 2027-01-01
  ([#208](https://github.com/osdlc/skillwright/issues/208)).

## Why

Two pipelines that each read, compile and write drift apart: one ignores a
key the other reads, or writes packs for fewer harnesses. One model and one
translator per harness keep every output in step.

The document is a separate type, not the model serialized: the model can then
change for the translators without breaking a reader. The CLI and the wasm
package share the type and the code that fills it, so they cannot differ.

## Options rejected

- Keep a pipeline per verb and merge their harness tables.

## Consequences

- `build` and `check` produce the same output for the same note.
- A new harness is added in one place.
- Changing the model changes the TypeScript types. The Obsidian plugin and
  agent-pants must follow.
- Unchanged: the `Vfs` seam and refusal tokens.

- A tool that presents skills reads the document and parses neither notes nor
  built packs.

## Reopen if

A harness's output cannot be produced from a harness-neutral model.
