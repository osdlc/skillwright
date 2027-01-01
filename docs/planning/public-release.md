# Public release: what is left

Status: draft plan, checked against the repository on 2026-12-28. The [roadmap](../spec/roadmap.md)
orders the CLI's features. This page lists the work around the CLI: how people find it, install it,
learn it and build on it.

"Owner" marks a step only the owner can decide.

## Done

- The CLI ships on crates.io, GitHub Releases (four binaries and `install.sh`), npm, Homebrew and
  cargo-binstall. See [RELEASING.md](../../packages/rust/skillwright/RELEASING.md).
- On 2026-12-28, on a clean Linux x86_64 machine, 0.12.3 installed from the published `install.sh`
  and ran from npm, and steps 1 to 3 of the [getting started guide](../guide/getting-started.md)
  worked as written.
- The release workflow runs `install.sh` against the release's own files, and checks
  `cargo binstall` on Linux and macOS. The `cargo binstall` check only reports; it does not fail
  the release.
- The [structure spec](../spec/structure-v2.md), the
  [`skillwright.md` reference](../reference/skillwright-md.md) and the
  [field reference](../reference/fields.md) are written and linked from the README.
- The skillwright plugin is in the osdlc marketplace.

## Repository

- [ ] List all five install channels in the README. It leaves out `install.sh` and
      `cargo binstall`.
- [ ] Add issue and pull request templates.
- [ ] Owner: set the repository's description, topics and homepage.

## Licence and name

The code is `MIT OR Apache-2.0`, at the user's option.

- [ ] Owner: record why in [../decisions](../decisions/README.md). No record says so today.
- [ ] Owner: write a short trademark policy for the name and logo, separate from the code licence.

## Spec and conformance corpus

The structure spec is the product's API. A corpus of cases would let the Rust crate, the wasm
package and a third-party implementation prove that they follow it. Prior art is
[osdlc/osdlc's conformance suites](https://github.com/osdlc/osdlc/tree/main/packages/conformance).

Each case is a folder `cases/<id>/`:

- `case.md` holds `id`, `title`, the spec section, a status (required, optional or experimental),
  the harnesses, and the expected result: success, or a stable refusal token.
- `input/` is a vault.
- `expected/<harness>/` is the exact output tree, or `expected/error.md` for a refusal.

Comparison is byte for byte, with stated normalisations such as line endings.

- [ ] Design the case format, and run one case.
- [ ] Turn the existing test fixtures into cases.
- [ ] Add a Rust runner and a wasm runner to CI.
- [ ] Link each case to its spec section and each spec rule to its cases, with a check that finds
      the unlinked ones.
- [ ] Publish the corpus beside the spec.
- [ ] Owner: decide whether the vault model aims to be compatible with
      [Agent Skills](https://agentskills.io) as a superset, and with Google's Open Knowledge
      Format.
- [ ] Owner: for 1.0, say which keys and file formats are stable.

## Publishing into another repository's marketplace

A plugin's source can live in one repository while its marketplace lives in another. M3 in the
roadmap covers copying output to a location. Not covered there:

- [ ] Reference instead of copy: a marketplace entry that points at the plugin's own repository.
      Record in the harness reference which harnesses support it.
- [ ] Owner: decide whether a vault names its target marketplace, and where.

Several repositories must be able to feed one marketplace without overwriting each other's plugins,
in either mode. Both modes need cases in the conformance corpus.

## Web UI

`skillwright ui` would start a local server and serve a UI for browsing and editing a vault.

- [ ] Measure first. Compare the release binary per platform as it is, with a compressed static UI
      embedded, and with the UI downloaded on first use. For scale, 0.3.7 was 5.1 to 6.1 MiB.
- [ ] Owner: choose between embedded and separate from those sizes.
- [ ] List the endpoints the UI needs, and decide where the note-editing logic lives. M6 in the
      roadmap brings the same verbs to the CLI, so they should share one implementation.
- [ ] Ship `skillwright ui` with nothing else to install.

## Marketplace site generator

Generate a static website for a marketplace from its vault: plugins, skills, commands and agents,
with install instructions for each harness.

Decided by the owner: the work is split in two. The CLI prints the marketplace model as JSON, and a
separate TypeScript library builds the site from it. The library never parses a note, so it cannot
disagree with skillwright, and the CLI carries no HTML or theme. This replaces the earlier
recommendation, a generator inside the CLI that writes plain HTML with no Node.

- [x] Print the model: `skillwright model`, described in the
      [model JSON reference](../reference/model-json.md)
      ([#208](https://github.com/osdlc/skillwright/issues/208)).
- [ ] Build the site library ([#209](https://github.com/osdlc/skillwright/issues/209)).
- [ ] Publish the osdlc marketplace's site with it.

## Website, tutorials and videos

[`site/`](../../site/README.md) holds a landing page.

- [ ] Owner: pick the domain and hosting, then publish it.
- [ ] Add the harness reference as pages generated from
      [its data](https://github.com/osdlc/osdlc/tree/main/packages/corpora/harness-reference), with
      a changelog of capability changes for each harness. Older behaviour is often undocumented, so
      a field's history may start at its first observation.
- [ ] Tutorial: turn existing `.claude/skills` into a vault. It waits for M5, Adopt.
- [ ] Tutorial: publish a team marketplace.
- [ ] Put the getting started guide and how-to guides on the site.
- [ ] Generate a command reference from the CLI's help, and a key reference from the field schema,
      and rebuild both on each release.
- [ ] Script terminal demos as [VHS](https://github.com/charmbracelet/vhs) tapes and render them on
      each release, so they do not go stale.
- [ ] Later: narrated explainer videos.

## Editor plugins (later)

- [ ] Obsidian. Owner: confirm it is wanted.
- [ ] VS Code.
- [ ] IntelliJ.

## Ideas, not prioritised

- A browser playground on the wasm build: paste a note, see each harness's output.
- Lint that knows each harness's limits, such as a description too long for one of them.
- An example vault repository, and starter templates.
- A GitHub Action that builds and checks a vault in CI and publishes on a tag, and a pre-commit
  hook.
- A JSON Schema for `skillwright.md` and note frontmatter, submitted to SchemaStore, so editors
  complete keys without a plugin.
- Adopt more than `SKILL.md` folders: Cursor rules and `AGENTS.md`.
- An MCP server mode.
- Shell completions, a man page and `skillwright doctor`.
- Signed and notarised macOS binaries, and attestations and an SBOM for the GitHub Release files.
- A "what changed" feed for the harness reference.
- Content pulled from another source (a vault, a URL, a pinned git ref), with its origin recorded
  and a check for upstream changes.

## Out of scope

- Windows builds, Scoop and winget. The crate does not support Windows yet.
- `.deb` and `.rpm` packages.
- Renaming the `tradecraft-*` crates.
