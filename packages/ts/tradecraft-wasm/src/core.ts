/**
 * The seam to the Rust core — `tradecraft-core`, reached through the
 * WASM binding that `pnpm run build:wasm` writes to `wasm/`
 * (`packages/rust/tradecraft-wasm`).
 *
 * This is the ONLY file in the package that imports the wasm glue. Nothing
 * above this module may decide anything an export
 * involves — parsing a skill note, resolving links, choosing a target's
 * layout, deciding whether a destination file may be overwritten all live
 * in the core. This file's job is the JSON boundary and turning a thrown
 * `CoreError` into a typed one, exactly mirroring what
 * `@osdlc/yaml-splice`'s `index.ts` does for `yaml-splice-wasm`.
 *
 * The binding's exports (`packages/rust/tradecraft-wasm/src/lib.rs`):
 *
 * | Export | Reaches | Serves |
 * |---|---|---|
 * | `discoverComponents` | the vault scan | `build`, `check`, and whatever needs a roster |
 * | `buildVault` | every marketplace, planned then written all or none | `build`, and `check` through `mode` |
 * | `loadMarketplace` | the marketplace, loaded and resolved, in the binding's own narrow shape | a host that wants structure rather than files |
 * | `loadModel` | the marketplace, loaded and resolved, as the document `skillwright model` prints | a tool that presents plugins and skills, bodies included |
 * | `knownTargets` | the harness names | every verb that takes a harness name |
 * | `parseRootFile` | the `skillwright.md` reader | a host reading the root file |
 *
 * A mode is a key on a request, never an export of its own — `check` is
 * `buildVault` with `mode: "check"`. This file never predicts what it would
 * do: the core runs the identical path without writing and hands back the report
 * the write would have produced.
 *
 * No request carries configuration: the core reads `skillwright.md` through
 * the vfs, and a request's `harnesses` only narrows its `build.harnesses`.
 */

import {
  buildVault as buildVaultWasm,
  discoverComponents as discoverComponentsWasm,
  loadMarketplace as loadMarketplaceWasm,
  loadModel as loadModelWasm,
  knownTargets as knownTargetsWasm,
  parseRootFile as parseRootFileWasm,
} from '#wasm'

import type { Vfs } from './node-vfs.ts'

import type {
  DiscoverRequest,
  DiscoveryReport,
  LoadRequest as GeneratedLoadRequest,
  Marketplace,
  MarketplaceModel,
  RootFile,
  Harness,
  VaultReport,
  VaultRequest as GeneratedVaultRequest,
} from './core.generated.ts'

/**
 * Every request and report shape, generated from the Rust source by
 * `tradecraft-typegen` and re-exported here so this file stays the package's
 * one door to the core.
 *
 * Re-exported, never re-declared, except for the `harnesses` of the two
 * requests, below, typed as {@link Harness} lists.
 * Everything else here is exactly what
 * `tradecraft-typegen` read off the Rust source.
 * Regenerate with `cargo run -p tradecraft-typegen`; `cargo test -p tradecraft-typegen`
 * fails when the committed file is behind the Rust source, and a test in this
 * package fails when src/core.generated.ts differs from the crate's copy.
 */
export type {
  Asset,
  ContainerIdentity,
  DiscoveredComponent,
  DiscoveryReport,
  DiscoverRequest,
  DiscoveryWarning,
  EntityKind,
  ExportMode,
  ExportReport,
  ExportUnit,
  Marketplace,
  MarketplaceRefusal,
  MarketplaceReport,
  Plugin,
  Position,
  Component,
  RootFile,
  SharedDefaults,
  BuildSettings,
  BumpSettings,
  PatchScheme,
  SkillId,
  SkippedNote,
  StaleKind,
  Harness,
  UnitStatus,
  VaultReport,
  VersionBumpSuggestion,
  ArgumentModel,
  ComponentModel,
  FileModel,
  LinkForm,
  MarketplaceModel,
  PluginModel,
  ResolvedModel,
  SegmentModel,
  SharedFileModel,
  WasmExportsWithoutJson,
  WasmRequests,
  WasmResponses,
} from './core.generated.ts'

/** The generated `VaultRequest`, with `harnesses` typed as {@link Harness} lists. */
export type VaultRequest = Omit<GeneratedVaultRequest, 'harnesses'> & {
  harnesses?: Harness[]
}

/** The generated `LoadRequest`, with `harnesses` typed as {@link Harness} lists. */
export type LoadRequest = Omit<GeneratedLoadRequest, 'harnesses'> & {
  harnesses?: Harness[]
}

/**
 * The `CoreError` variant names, exhaustively — see
 * `packages/rust/tradecraft-core/src/error.rs`. A thrown wasm `Error`'s `.name` is
 * set to one of these by `packages/rust/tradecraft-wasm/src/lib.rs::variant_name`.
 */
export type CoreErrorName =
  | 'PathEscapesRoot'
  | 'Io'
  | 'Refused'
  | 'Projection'
  /**
   * The marketplace commit failed part-way through its root swaps and rolled
   * back. Its own name, not a `Refused`, because a caller has to be able to
   * tell "nothing happened" from "something happened and was undone".
   */
  | 'SwapFailed'

const CORE_ERROR_NAMES: ReadonlySet<string> = new Set<CoreErrorName>([
  'PathEscapesRoot',
  'Io',
  'Refused',
  'Projection',
  'SwapFailed',
])

/**
 * A typed refusal or failure from the Rust core, thrown by the exports
 * in place of the raw bindgen error. `coreName` is `"Unknown"` for a boundary
 * failure that never reached the core (bad JSON in, unserializable report
 * out) — see `packages/rust/tradecraft-wasm/src/lib.rs`'s `throwable`.
 */
export class CoreError extends Error {
  readonly coreName: CoreErrorName | 'Unknown'
  /** A `Refused` error's reason token, such as `unsafe-path`. */
  readonly token: string | undefined

  constructor(message: string, coreName: CoreErrorName | 'Unknown', token?: string) {
    super(message)
    this.name = 'CoreError'
    this.coreName = coreName
    this.token = token
  }
}

function toCoreError(raw: unknown): CoreError {
  if (raw instanceof Error) {
    const coreName: CoreErrorName | 'Unknown' = CORE_ERROR_NAMES.has(raw.name)
      ? (raw.name as CoreErrorName)
      : 'Unknown'
    const token = 'token' in raw && typeof raw.token === 'string' ? raw.token : undefined
    return new CoreError(raw.message, coreName, token)
  }
  return new CoreError(String(raw), 'Unknown')
}

/**
 * Every harness name this build knows — `tradecraft_core::harness::KNOWN_TARGETS`,
 * verbatim and in report order. A name typed on a command line and a name in
 * `build.harnesses` are checked against the same values.
 */
export function knownTargets(): Harness[] {
  return callCore<Harness[]>(() => knownTargetsWasm())
}

// --- discovery ---------------------------------------------------------------

/**
 * Every note under the vault's `marketplaces/`, vetted and sorted
 * by name, and every note the scan could not read.
 *
 * A bad note stops itself, not the scan: one half-written draft in a shared
 * vault must not block everybody else's build. What still throws is what is
 * not a fact about one note — a vault outside the layout (every problem in
 * one message), a duplicate name, a symlink. A caller that ignores `skipped`
 * would treat the vault as holding only what was listed, so report `skipped`
 * too.
 */
export function discoverComponents(vfs: Vfs, request: DiscoverRequest): DiscoveryReport {
  return callCore<DiscoveryReport>(() => discoverComponentsWasm(vfs, JSON.stringify(request)))
}

// --- the marketplace ---------------------------------------------------------

/**
 * Build or check every marketplace of the vault, or the one `marketplace`
 * names, each into its `<vault_root>/dist/<m>/`. Every marketplace is planned
 * before any is written, and a build writes all of them or none: a failed
 * swap rolls back every marketplace already swapped.
 *
 * A check of one marketplace may set `compare_with`, another built folder to
 * compare with in place of `dist/<m>/`.
 *
 * Throws {@link CoreError} for the first marketplace's refusal, with nothing
 * written, for a failed swap, and for `compare_with` on a build or on a
 * request for several marketplaces.
 */
export function buildVault(vfs: Vfs, request: VaultRequest): VaultReport {
  return callCore<VaultReport>(() => buildVaultWasm(vfs, JSON.stringify(request)))
}

/**
 * Load one marketplace of the vault and write nothing: every plugin and its
 * members, each with its description, the skills it calls and the files it
 * carries. `marketplace` names it, and is required when the vault holds more
 * than one.
 *
 * The structure of the model `buildVault` translates into files, so a host
 * that wants a vault's structure reads it here rather than parsing a built
 * tree. The rendered bodies do not cross.
 *
 * Throws {@link CoreError} for everything the load refuses — a vault outside
 * the layout, no `marketplace` on a vault of several, an unreadable member
 * note, a call that names no skill, an empty marketplace.
 */
export function loadMarketplace(vfs: Vfs, request: LoadRequest): Marketplace {
  return callCore<Marketplace>(() => loadMarketplaceWasm(vfs, JSON.stringify(request)))
}

/**
 * Load one marketplace of the vault as the document `skillwright model`
 * prints, and write nothing: each plugin's manifest fields, each skill and
 * command with its body as segments, and how each harness calls it.
 * `marketplace` names it, and is required when the vault holds more than one.
 *
 * `schema_version` rises when a change can break a reader. The format is
 * described in docs/reference/model-json.md of osdlc/skillwright.
 *
 * Throws {@link CoreError} for everything a build refuses in the vault, and
 * for no `marketplace` on a vault of several.
 */
export function loadModel(vfs: Vfs, request: LoadRequest): MarketplaceModel {
  return callCore<MarketplaceModel>(() => loadModelWasm(vfs, JSON.stringify(request)))
}

// --- the root file -----------------------------------------------------------

/**
 * Read a `skillwright.md`'s text, with the reader the CLI uses. Finding the
 * file is the caller's; an unknown key comes back in `warnings`. A build
 * reads the file itself; this is for a host that shows it.
 *
 * @throws {CoreError} on frontmatter that is not a mapping, or a known key of
 * the wrong shape.
 */
export function parseRootFile(text: string): RootFile {
  return callCore<RootFile>(() => parseRootFileWasm(text))
}

/**
 * One call into the binding: run it, parse the report it hands back, and turn
 * whatever it threw into a {@link CoreError}.
 *
 * The shape every export above shares, said once. Nothing decided here — the
 * generic is the report's type, and the only judgement in the function is that
 * a thrown value is an error rather than a result.
 */
function callCore<T>(call: () => string): T {
  let resultJson: string
  try {
    resultJson = call()
  } catch (raw) {
    throw toCoreError(raw)
  }
  return JSON.parse(resultJson) as T
}
