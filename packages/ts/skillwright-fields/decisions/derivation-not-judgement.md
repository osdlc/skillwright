# Derivation, not judgement

Accepted 2026-12-19.

## Decision

This package computes values. It does not decide whether a value is allowed.

A rule is in when it computes the same value the Rust core computes, and has
to answer between keystrokes: the slug a name becomes, the hint an arguments
list renders to, the keywords a write stores. A rule is out when it judges
admissibility: whether a name is allowed, whether a description fits the
spec's cap, whether a slug collides with a note already in the marketplace.

`validateArguments` is the one judging export. It checks the four `arguments`
rules, which need only the list in front of the editor, so a form can mark
every bad row at once. The core still refuses a bad write.

## Why

Judgement needs the vault, so one backend call that runs `tradecraft-core`
answers it for every field. A second copy of those rules in TypeScript would
be a second opinion, and the two would drift.

What a network round trip cannot serve is what has to answer between
keystrokes. That is the whole of this package.

## Options rejected

- Port the core's validation rules. They would drift from the core.
- Call the core for every keystroke. A round trip per keystroke is too slow.

## Consequences

- A value this package accepts can still be refused at save time.
- Every rule here has a Rust original and a shared test vector
  (`field-parity.json`).

## Reopen if

An editor needs a judgement that does not need the vault and the core cannot
serve it fast enough.
