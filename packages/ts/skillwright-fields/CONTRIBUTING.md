# Contributing

Thanks for your interest in `@osdlc/skillwright-fields`.

## Issues

Report bugs and ask for features in the
[issue tracker](https://github.com/osdlc/skillwright/issues). For a bug, include the library
version, your runtime and its version, your operating system, and the call and inputs that
misbehave. Report security problems privately. See [SECURITY.md](./SECURITY.md).

## Pull requests

This package lives in [osdlc/skillwright](https://github.com/osdlc/skillwright) under
`packages/ts/skillwright-fields`. Open pull requests there. They are reviewed and merged there.

## Where a change goes

The Rust side is the original: `tradecraft-core` (`packages/rust/tradecraft-core`) for the slug and
the arguments rules, and the `agent-adapt` crate for the hint. A change to what a rule computes goes
into the Rust first, and into `packages/rust/tradecraft-core/tests/fixtures/field-parity.json`. This
package must then pass the same file. The package's version is independent of the crates'.

## Running the tests

The repository is a pnpm workspace. Install from the repository root, then work in the package
directory. The tests run under [Vitest](https://vitest.dev) and need no network.

```sh
pnpm install
cd packages/ts/skillwright-fields
pnpm run build
pnpm test
```

Other checks:

```sh
pnpm run typecheck
pnpm run lint
pnpm run format:check
pnpm run coverage
```

## Code style

- TypeScript, ES modules, and explicit `.ts` import paths.
- Prettier formats the code and oxlint checks it. Run `pnpm run format` and `pnpm run lint` before
  you commit.
- Tag every new export `@stable` or `@experimental` in its doc comment, and add an example for it
  to `examples/items.test.ts`. `tests/tiers.test.ts` fails on an untagged export.
- Add a test for each behaviour change or bug fix.
- Add a changeset with `pnpm changeset` at the repository root for a change users can see.

## Releasing

Releases run from `.github/workflows/packages-publish.yml` with Changesets, and publish to npm by
trusted publishing. The first publish of a new package is a one-time step by an owner: publish a
placeholder with `npm publish --access public` from a signed-in session, then add the trusted
publisher on npmjs.com for repository `osdlc/skillwright`, workflow `packages-publish.yml`,
and no environment: npm checks the calling job, which has none. After that the workflow publishes every version that is not on npm.
