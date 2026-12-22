# @osdlc/skillwright-fields

The values a skill editor computes between keystrokes, before a skillwright
skill note exists: the slug a typed name becomes, the `argument-hint` an
arguments list renders to, the keyword list a write stores, the SPDX shortcuts
a licence field offers.

It is for people building a form or editor over skillwright notes (Agent Skills
frontmatter) who cannot wait for a round trip per keystroke. It has no
dependencies and no DOM, and runs the same rules as skillwright's Rust core.

Not for you if:

- you need to know whether a note is valid. That is the core's answer, and it
  needs the whole vault. Run
  [`tradecraft-core`](https://github.com/osdlc/skillwright/tree/main/packages/rust/tradecraft-core)
  or, from Node, [`@osdlc/tradecraft-wasm`](https://github.com/osdlc/skillwright/tree/main/packages/ts/tradecraft-wasm).
  The wasm package runs the real core, but it is async and reads files, so it
  does not suit a per-keystroke preview.
- you want to parse or lint `SKILL.md` files in general. Use a general Agent
  Skills library such as [`agent-skills-ts-sdk`](https://www.npmjs.com/package/agent-skills-ts-sdk).
  It has no slug, `argument-hint` or arguments rules of skillwright's.

Most exports mirror `tradecraft-core`. `deriveArgumentHint` mirrors the
[`agent-adapt`](https://github.com/osdlc/osdlc/tree/main/packages/rust/agent-adapt)
crate.

## Install

```sh
pnpm add @osdlc/skillwright-fields
```

ESM only. Node.js 22 or later, on any operating system. The package is plain
JavaScript with no platform code. Only Node is tested.

## Use

```ts
import {
  deriveArgumentHint,
  slugifyName,
  validateArguments,
  type SkillArgument,
} from '@osdlc/skillwright-fields'

slugifyName('My Skill!') // 'my-skill'

const args: SkillArgument[] = [
  { name: 'pr', description: null, required: true, values: null, default: null },
  { name: 'format', description: null, required: false, values: ['md', 'json'], default: 'md' },
]
deriveArgumentHint(args) // '<pr> [format: md|json=md]'
validateArguments(args) // [] — every rule violation, per row, in declaration order
```

`examples/items.test.ts` runs one example per export, and checks that the block
above is `examples/readme-snippet.ts`.

## API

Every export has an example in `examples/items.test.ts`. Stable items follow
semver within 0.x: a breaking change bumps the minor version. Items tagged
`@experimental` in the source can change in any release.

| Export | Tier | Answers |
|---|---|---|
| `slugifyName` | stable | The slug a typed name becomes: `tradecraft_core::discover::slugify`. Never truncates. |
| `validateArguments`, `issuesForRow` | stable | The four `arguments` rules, per row, all at once: `tradecraft_core::frontmatter`'s argument validation. |
| `emptyArgument` | stable | A fresh argument row. |
| `deriveArgumentHint` | stable | The `argument-hint` a list of arguments renders to: `agent_adapt::render::derive_argument_hint`. |
| `normalizeKeywords` | stable | The `keywords` list a write stores: trimmed, de-duplicated case-insensitively, in order. |
| `LICENSE_CHOICES` | stable | The SPDX shortcuts a licence field offers, in display order. A set of shortcuts, not a validator: any other SPDX identifier is a legal value. |
| `normalizeLicenseInput` | stable | The value a licence field stores: trimmed, or `null` when blank. |
| `parseIdentityValue` | stable | The display name inside a serialized `owner` / `author`, in either dialect. |
| `isSlug` | experimental | Whether a name is in the Agent Skills spec's `name` language, `^[a-z0-9]+(-[a-z0-9]+)*$`. |
| `DESCRIPTION_MAX_LEN` | experimental | The spec's 1024-character `description` cap, for a field's `maxlength` and counter. |
| `SkillArgument`, `ArgumentIssue`, `LicenseChoice` | stable | The types of the above. |

## Derivation, not judgement

A rule belongs here when it computes a value the same way the Rust side
computes it. It does not belong here when it decides whether a value is
allowed. See [decisions/derivation-not-judgement.md](./decisions/derivation-not-judgement.md).

## No host types

Nothing here imports a generated wire type. `SkillArgument` is this package's
own model, structurally identical to `agent_adapt::model::Argument`, so an app
passes its generated equivalent straight in. See
[decisions/no-host-types.md](./decisions/no-host-types.md).

## Parity with the Rust core

The slug, the arguments rules and the hint are tested against one shared file,
[`field-parity.json`](https://github.com/osdlc/skillwright/blob/main/packages/rust/tradecraft-core/tests/fixtures/field-parity.json).
`tradecraft-core` and `agent-adapt` read it in their tests, and this package
reads it in `tests/parity.test.ts`. A change to a rule on either side must
change the file, so both suites stay in step.

This package's version is independent of the Rust crates' versions. Parity is
by behaviour, checked by that file, not by a matching version number.

## Licence

Dual-licensed under [MIT](./LICENSE-MIT) or [Apache-2.0](./LICENSE-APACHE), at your option.
