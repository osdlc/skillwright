# Changesets

Each Markdown file here is a changeset: the npm packages a pull request
changes, the bump for each, and the summary that becomes the CHANGELOG entry.
Run `pnpm changeset` at the repository root to add one.

Only the TypeScript packages under `packages/ts/` are released this way. The
Rust crates and the skillwright binaries have their own routes
(`release-plz.yml`, `skillwright-release.yml`).

`@osdlc/skillwright-fields` is at 0.1.1 in its `package.json` and not on npm
yet, so its first release needs no changeset: the workflow publishes a version
that is not on npm. Add a changeset for every change after that.
