# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1]

First public release. Editor-side field derivations for skillwright skill notes: the pure values an
editor computes before a note exists. No dependencies, no DOM.

### Added

- `slugifyName` and `DESCRIPTION_MAX_LEN`: the slug a typed name becomes, and the description length
  cap.
- `validateArguments`, `issuesForRow`, `isSlug`, `emptyArgument`, and the `SkillArgument` and
  `ArgumentIssue` types: the four `arguments` rules, checked per row.
- `deriveArgumentHint`: the `argument-hint` an arguments list renders to.
- `normalizeKeywords`: the keyword list a write stores.
- `LICENSE_CHOICES`, `normalizeLicenseInput` and the `LicenseChoice` type: SPDX licence shortcuts.
- `parseIdentityValue`: the display name inside a serialized `owner` or `author` value.
- API tiers: every export is tagged `@stable` or `@experimental` in its doc comment. `isSlug` and
  `DESCRIPTION_MAX_LEN` are experimental.
- Built to `dist/` with type declarations; `exports` points there.
- A shared parity file with `tradecraft-core` and `agent-adapt`, read by both test suites.

### Fixed

- `deriveArgumentHint` trims each argument's name, values and default and drops blank values and a
  blank default, the way the Rust renderer reads them.

## History before the first public release

These versions were never published. They are rebuilt from the git history.

### [0.1.0] - 2026-09-11 (unpublished)

#### Added

- First cut: the field derivations listed above, with tests.
