/**
 * GENERATED FILE — do not edit. Run `cargo run -p tradecraft-typegen`.
 *
 * The request and response types of every `#[wasm_bindgen]` export in
 * `tradecraft-wasm/src/lib.rs`, read out of the Rust source that defines
 * them. The wire is a JSON string in and a JSON string out, so nothing in
 * TypeScript checks its shape; this file is what makes the compiler check it.
 * `cargo test -p tradecraft-typegen` fails when this file is stale, so a Rust
 * type that moves without its TypeScript fails the pull request.
 *
 * Optionality follows the direction. A request field serde can default is
 * optional here; a response field is `| null` unless the Rust side skips it
 * when empty.
 *
 * Doc comments are the Rust ones, verbatim, so there is one description of
 * each field rather than two that can disagree.
 */

/** A harness a marketplace is built for. */
export type Harness = "claude" | "codex" | "cursor" | "pi";

/** A parsed root file. */
export interface RootFile {
  /** The shared defaults. */
  defaults: SharedDefaults;

  /** The `build:` block. */
  build: BuildSettings;

  /** One line per key the file carries that skillwright does not read. */
  warnings?: string[];
}

/**
 * The root file's shared defaults: the keys the key table marks as
 * inherited. Every marketplace and plugin takes each one it does not set.
 */
export interface SharedDefaults {
  /** `author`: a name or `{name, email, url}`. */
  author?: unknown;

  /** `license`, an SPDX expression. */
  license?: string;

  /** `repository`, the source repository URL. */
  repository?: string;

  /** `homepage`, the documentation URL. */
  homepage?: string;

  /**
   * The harness blocks (`claude:`, `codex:`, `cursor:`, `pi:`), keyed by
   * harness. Inherited key by key.
   */
  blocks?: Record<string, Record<string, unknown>>;
}

/** The `build:` block: how skillwright runs, never what lands in a manifest. */
export interface BuildSettings {
  /** Which harnesses to build. Absent means all of them. */
  harnesses?: string[];

  /** How `bump` writes a version. */
  bump?: BumpSettings;
}

/** `build.bump`: how `bump` writes a version. */
export interface BumpSettings {
  /** How a bump writes the patch number. */
  patch: PatchScheme;
}

/** How `bump` writes the patch number of the version it sets. */
export type PatchScheme = "increment" | "timestamp";

/**
 * What crosses as `request_json` for [`discover_components`].
 *
 * The one wire shape this crate owns: `discover_components` takes its vault
 * root as a loose parameter, so there is no core struct to read.
 */
export interface DiscoverRequest {
  /**
   * Absolute path to the vault root, the folder holding `skillwright.md`
   * and `marketplaces/`.
   */
  vault_root: string;
}

/**
 * What one scan found, and what it could not read.
 *
 * Two lists rather than a `Result`, because a vault is a shared tree and a
 * note nobody else owns must not decide whether everybody else's build
 * runs. Every caller reads both: the components are the roster, and
 * [`Self::skipped`] is the part of the vault this answer does not cover.
 */
export interface DiscoveryReport {
  /** Every note the scan read, sorted by name. */
  components: DiscoveredComponent[];

  /** Every note the scan could not read, in path order. */
  skipped: SkippedNote[];

  /**
   * What the scan has to say about notes it admitted, in path order. An
   * entry [`DiscoveryWarning::is_error`] names is one a build refuses.
   */
  warnings: DiscoveryWarning[];
}

/** One component, as discovery hands it to the verbs. */
export interface DiscoveredComponent {
  /**
   * Where the note sits: its marketplace, plugin, kind and folder name,
   * which the layout has checked against the name rule.
   */
  position: Position;

  /**
   * The frontmatter `description`, ≤1024 characters. Empty when the note
   * wrote none. A build refuses a skill, command or agent with none
   * ([`Self::lacks_description`]); a container need not have one.
   */
  description: string;

  /** Absolute path of the entry note. */
  entry_path: string;

  /** The folder this note owns, the one named for it. */
  bundle_root: string | null;

  /**
   * Files this note owns, relative to [`Self::bundle_root`] and
   * forward-slashed, sorted. A plugin does not own its components' files.
   */
  resources: string[];

  /**
   * The entry's path relative to the vault root, forward-slashed — the
   * spelling reports and provenance markers print.
   */
  vault_relative_path: string;

  /**
   * The manifest fields this note publishes under, read from its own
   * frontmatter.
   *
   * Carried for every kind and consulted for two: a marketplace note names
   * the distribution, a plugin note names the pack. A skill's is silent in
   * every vault worth having, because a skill's manifest entry is derived
   * from the skill and a second spelling of it could only disagree.
   *
   * Surfaced here rather than left in the note because the scan is the only
   * pass that reads a container note at all — [`crate::export`] renders
   * from what discovery hands it and never opens a file of its own.
   */
  identity: ContainerIdentity;

  /**
   * The note's harness blocks (`claude:`, `codex:`, `cursor:`, `pi:`),
   * keyed by harness. A container's are merged over the manifests it
   * generates and inherited by its members.
   */
  blocks?: Record<string, unknown>;

  /**
   * Keys the key table does not list for this kind, sorted. The scan
   * warns about each.
   */
  unknown_keys?: string[];
}

/**
 * What a path under the root is, by its position. On the wire, `at` names
 * the variant.
 */
export type Position =
  /** `marketplaces/<m>/<m>.md`. */
  | {
      at: "marketplace";
      /** The marketplace folder. */
      marketplace: string;
    }
  /** `marketplaces/<m>/plugins/<p>/<p>.md`. */
  | {
      at: "plugin";
      /** The marketplace folder. */
      marketplace: string;
      /** The plugin folder. */
      plugin: string;
    }
  /** `marketplaces/<m>/plugins/<p>/<kind>/<c>/<c>.md`. */
  | {
      at: "component";
      /** The marketplace folder. */
      marketplace: string;
      /** The plugin folder. */
      plugin: string;
      /** The component's kind, from its kind folder. */
      kind: EntityKind;
      /** The component folder. */
      name: string;
    };

/**
 * Which kind of unit a note is: what the folder it sits in names.
 *
 * `mcp-server` is named by the decision as a later kind and is deliberately
 * not a variant yet.
 *
 * # A kind in the vocabulary need not ship
 *
 * Entering the vocabulary makes a note *discoverable*: a scan can list it and
 * say what it is. A build ships only the kinds a pack has a place for.
 */
export type EntityKind = "skill" | "plugin" | "command" | "agent" | "marketplace";

/**
 * What a container note says about the thing it names: the manifest fields
 * a marketplace or a plugin publishes under. Its fields are the key table's
 * identity rows ([`crate::keys::identity_keys`]).
 *
 * Read only on a container: the same words on a skill are the skill's own
 * (`license`) or unknown. A field a kind does not read stays unset.
 *
 * **Every field is optional and every absence has a default**, resolved by
 * [`crate::export`] rather than here, because the defaults are a property of
 * the manifest dialect being written and not of the note. An unset field is
 * left out of the JSON form, so absent and unset are the same thing.
 *
 * `owner` and `author` are [`Value`] rather than `String` because an author
 * may spell either as `{name, email, url}`, and narrowing them here would
 * refuse a shape the manifest accepts.
 *
 * The root file, the build config and a plugin's overrides embed this struct,
 * flattened, so its fields sit at their top level on the wire.
 */
export interface ContainerIdentity {
  /**
   * `owner`, a marketplace's only: a name or `{name, email, url}`. A string
   * is normalised to `{name: …}` in a manifest, because Claude and Cursor
   * require an object. Absent, the marketplace's name stands in.
   */
  owner?: unknown;

  /**
   * `author`: a name or `{name, email, url}`. A string is normalised to
   * `{name: …}`; Cursor drops `url`. A marketplace's is the default for
   * each plugin.
   */
  author?: unknown;

  /**
   * `display_name`: Codex's `interface.displayName`, the name when absent.
   * On a plugin, also Cursor's `displayName` on its manifest and its
   * catalog entry, absent by default; `cursor.displayName` overrides it.
   * Never inherited.
   */
  display_name?: string;

  /**
   * `license`, an SPDX expression, passed through. A plugin's defaults to
   * the marketplace's, then `UNLICENSED`.
   */
  license?: string;

  /**
   * `keywords`, a plugin's only. Default empty. Also the Claude and Cursor
   * marketplace entry's `tags`; Pi's `package.json` adds `pi-package`.
   */
  keywords?: string[];

  /**
   * `category`, a plugin's only. Codex always writes it, default
   * `Productivity`; Claude and Cursor write it on the marketplace entry
   * only when it is set.
   */
  category?: string;

  /**
   * `version`, the container's own. A plugin's defaults to `0.1.0`, with a
   * warning.
   */
  version?: string;

  /**
   * `repository`, the source repository URL, written into every manifest
   * that has the field. A marketplace's is the default for each plugin.
   */
  repository?: string;

  /**
   * `homepage`, the documentation URL, written into every manifest that
   * has the field. A marketplace's is the default for each plugin.
   */
  homepage?: string;
}

/** One note the scan could not read, and why. */
export interface SkippedNote {
  /**
   * The note's path relative to the vault root, forward-slashed — the same
   * spelling every other report prints.
   */
  path: string;

  /**
   * The refusal's token, from [`crate::refusal`]. An error with no token,
   * such as a file that cannot be read, is `unreadable-note`.
   */
  reason: string;

  /** The sentence naming what is wrong, after the reason token. */
  detail: string;

  /**
   * The plugin folder holding this note.
   *
   * A pack build checks its own members against this: a pack never ships
   * a subset silently. `None` where no plugin folder
   * holds it: the note joins no pack, and no pack is blocked.
   */
  plugin: string | null;
}

/** One note the scan admitted, and what is wrong with it. */
export interface DiscoveryWarning {
  /** Vault-relative and forward-slashed, as [`SkippedNote::path`]. */
  path: string;

  /**
   * A closed-set token: `missing-description` from the scan;
   * [`crate::export`] adds `missing-version` for a plugin.
   */
  reason: string;

  /** Extra detail for a person to read. */
  detail: string;
}

/**
 * A build or check of every marketplace in a vault, or of the marketplace or
 * plugin named.
 */
export interface VaultRequest {
  /** Absolute path to the vault root. */
  vault_root: string;

  /**
   * Which marketplace to build, by folder. Absent builds every one, or
   * with `plugin`, the one that holds it.
   */
  marketplace?: string;

  /**
   * Which plugin to build, by folder. The build writes only its packs and
   * its entry in each marketplace manifest. `marketplace` is needed when
   * several marketplaces hold a plugin of this name.
   */
  plugin?: string;

  /**
   * Which harnesses to build, by name. It replaces the root file's
   * `build.harnesses` for this run; empty means that list, and with no
   * list, every harness.
   *
   * A name no harness answers to is refused rather than ignored: silently
   * publishing other than was asked for is the failure this crate is
   * built around.
   */
  harnesses?: string[];

  /** Build, or check. Absent on the wire means [`ExportMode::Build`]. */
  mode?: ExportMode;

  /**
   * Check only: the built marketplace to compare the render with, in place
   * of `<root>/dist/<m>/`. `bump --changed-since` compares with a baseline
   * this way. It names one marketplace's output, so the request must
   * cover one marketplace. A build refuses it: a build always writes
   * `dist/<m>/`.
   */
  compare_with?: string;
}

/** Whether an export writes the marketplace, or only reports its drift. */
export type ExportMode = "build" | "check";

/** What [`build_vault`] did, or would do, per marketplace. */
export interface VaultReport {
  /** One report per marketplace, in folder order. */
  marketplaces: MarketplaceReport[];

  /**
   * The refused marketplaces, in folder order. A build that meets one
   * writes nothing.
   */
  refused?: MarketplaceRefusal[];
}

/** One marketplace's report in a [`VaultReport`]. */
export interface MarketplaceReport {
  /** The marketplace's folder name. */
  marketplace: string;

  /** Its export report. */
  report: ExportReport;
}

/** What one export did, or would do — per plugin, per root. */
export interface ExportReport {
  /**
   * The mode the report describes, which gives each [`UnitStatus`] its
   * verb.
   */
  mode: ExportMode;

  /** How many skills discovery found. */
  checked: number;

  /** Anything differs or is stale: drift for a check, a swap for a build. */
  changed: boolean;

  /**
   * One unit per plugin per root, one per marketplace manifest, plus whatever the
   * destination holds that the vault no longer produces, plus the members a
   * layout cannot carry. Ordered: the members no root carries first; then roots in
   * `claude`, `codex`, `cursor`, `pi` order; within a root, plugins by name, then the
   * manifest, then stale paths, then the members that root cannot carry.
   */
  units: ExportUnit[];

  /**
   * What the scan and the build have to say about admitted notes, in path
   * order.
   */
  warnings: DiscoveryWarning[];
}

/** One comparable unit of the marketplace. */
export type ExportUnit =
  /** One plugin directory in one root — its manifest and its skills. */
  | {
      unit: "plugin";
      /** The harness root the plugin sits in. */
      root: Harness;
      /** The plugin's name. */
      name: string;
      /** Member skills admitted to this root. */
      skills: number;
      /** Whether the plugin matches what is installed. */
      status: UnitStatus;
      /**
       * This plugin's members drifted from what is installed here, with
       * its own `version` unmoved since — the one-click bump a build
       * report can offer alongside `drift`/`written`. `None` for a plugin
       * that does not meet the rule, or that carries no `version` to
       * compare. See [`VersionBumpSuggestion`].
       */
      version_bump_suggestion: VersionBumpSuggestion | null;
    }
  /** One root's marketplace manifest. */
  | {
      unit: "manifest";
      /** The harness root the manifest sits in. */
      root: Harness;
      /** Whether the manifest matches what is installed. */
      status: UnitStatus;
    }
  /**
   * Present at the destination, absent from the render. `check` reports
   * it as drift; `build`'s swap removes it.
   *
   * `kind` is the difference between losing a whole pack and losing a
   * leftover file, which is not a difference a reader should have to
   * infer from the path.
   */
  | {
      unit: "stale";
      /** The harness root the path sits in. */
      root: Harness;
      /** The stale path, relative to the destination. */
      path: string;
      /** What the stale path is. */
      kind: StaleKind;
    }
  /**
   * A component the marketplace layout has no place for, named rather than
   * dropped.
   *
   * A pack has a place for skills, and for commands on a root whose
   * format carries them ([`crate::harness::PluginFormat::carries`]).
   * Everything else is named here rather than dropped; what a build must
   * not do is leave silently.
   *
   * `root` is the root that cannot carry it — a command on Codex, say.
   * `None` when no root can, as for an agent: the reason is the layout's,
   * so it is listed once.
   */
  | {
      unit: "not-carried";
      /** The root that cannot carry the component, or `None` when no root can. */
      root: Harness | null;
      /** The component's path in the vault. */
      path: string;
      /** The component's kind. */
      kind: EntityKind;
    };

/**
 * Whether a unit matches what is installed. [`ExportReport::mode`] gives
 * the verb: a check says `ok` or `drift`, a build `unchanged` or `written`.
 * Closed: a unit either matches or does not.
 */
export type UnitStatus = "same" | "differs";

/**
 * A plugin whose members changed since it was last built, with its own
 * `version` unmoved since: a suggestion to run `bump`.
 *
 * The version at the last build is the built `plugin.json`'s own
 * `"version"` field, read back.
 */
export interface VersionBumpSuggestion {
  /** The note's current `version`. */
  current_version: string;

  /**
   * The `version` the installed pack manifest carries. Equal to
   * `current_version` by construction — a suggestion exists exactly
   * because nothing moved to answer the members having changed.
   */
  published_version: string;
}

/**
 * What a stale path is, which decides how much a reader should care.
 *
 * The swap removes all three the same way. They are not the same news: a
 * plugin is a whole pack the marketplace stops carrying, a file is one
 * leftover, and a directory is a shape the destination kept after its
 * contents went. Reported separately rather than left to be read off the
 * path, which only says `plugins/<name>` for the first of them by
 * coincidence of layout.
 */
export type StaleKind = "plugin" | "file" | "empty-dir";

/** A marketplace that could not be planned, in a [`VaultReport`]. */
export interface MarketplaceRefusal {
  /** The marketplace's folder name. */
  marketplace: string;

  /** The refusal's token, or `None` for an error that is not a refusal. */
  token: string | null;

  /** What refused it, after the token: [`CoreError::detail`]. */
  detail: string;
}

/**
 * What a marketplace load reads: this vault, this marketplace of it, for
 * these harnesses. The root file's shared defaults and `build.harnesses` are
 * read from the vault, never passed.
 */
export interface LoadRequest {
  /** Absolute path to the vault. */
  vault_root: string;

  /**
   * Which marketplace to load, by folder. Absent names the vault's only
   * one.
   */
  marketplace?: string;

  /**
   * Which harnesses to load for, by canonical name. It replaces the root
   * file's `build.harnesses`; empty means that list. A body no harness
   * here admits is read but not resolved.
   */
  harnesses?: string[];
}

/** A vault's marketplace, as `loadMarketplace` returns it. */
export interface Marketplace {
  /** The name the marketplace publishes under. */
  name: string;

  /** Every plugin, by name. */
  plugins: Record<string, Plugin>;

  /** Components no plugin has a place for, such as agents. In path order. */
  uncarried: Component[];

  /** What the scan and the load noticed, in path order. */
  warnings: DiscoveryWarning[];

  /** How many skills the marketplace holds. */
  checked: number;
}

/** One plugin and what it carries. */
export interface Plugin {
  /** The plugin's name. */
  name: string;

  /** Its skills, in name order. */
  skills: Component[];

  /** Its commands, in name order. */
  commands: Component[];

  /** Files copied verbatim into the built plugin. */
  assets: Asset[];

  /**
   * The paths of the Markdown files in its shared `references/`, from the
   * plugin root.
   */
  references: string[];

  /**
   * The paths, from the plugin root, of the files of the marketplace's
   * `shared/` it uses. A file only a command or a hook uses ships only for
   * the harnesses that carry it.
   */
  shared: string[];

  /**
   * The harnesses that name this plugin's skills without the plugin
   * prefix their default adds.
   */
  bare_on?: Harness[];
}

/** A skill, a command or an agent. */
export interface Component {
  /** What it is. */
  kind: EntityKind;

  /** Its source name, never prefixed. */
  name: string;

  /** The note, vault-relative. */
  path: string;

  /** Its harness blocks, by harness. */
  blocks: Record<string, Record<string, unknown>>;

  /**
   * Its `description`. `None` when no harness the load is for admits the
   * component, because the load does not read such a note in full.
   */
  description: string | null;

  /**
   * Every skill or command its body calls, in body order. Empty when no
   * harness the load is for admits the component.
   */
  calls: SkillId[];

  /** The paths of the files it carries, relative to its own directory. */
  resources: string[];
}

/** A skill or command as a call names it. */
export interface SkillId {
  /** The plugin it ships in. */
  plugin: string;

  /** Its source name. */
  name: string;

  /**
   * A skill or a command. The call index also holds agents, and a call
   * to one is refused: no pack contains agents.
   */
  kind: EntityKind;
}

/** A file copied verbatim into a pack. */
export interface Asset {
  /** Where it lands, relative to the pack's own directory. */
  dest: string;

  /** Whether it is executable. */
  executable: boolean;
}

/** One marketplace of a vault, loaded and resolved. */
export interface MarketplaceModel {
  /**
   * The version of this format. It rises when a change can break a reader,
   * and not when a field is added.
   */
  schema_version: number;

  /** The name the marketplace publishes under. */
  name: string;

  /** Its note's `description`. */
  description: string | null;

  /** Its note's `version`. */
  version: string | null;

  /**
   * Who publishes it: an object with a `name`, and an `email` and a `url`
   * when stated. Its `name` is the marketplace's when the note names no
   * owner.
   */
  owner: unknown;

  /** The harnesses this document was made for, in report order. */
  harnesses: Harness[];

  /** Every plugin, in name order. */
  plugins: PluginModel[];

  /**
   * Components no pack has a place for, such as agents, in path order.
   * They are never resolved.
   */
  uncarried: ComponentModel[];

  /** What the load noticed, in path order. */
  warnings: DiscoveryWarning[];
}

/**
 * One plugin. Its manifest fields are the ones a build writes, with the
 * marketplace's and the root file's where the plugin inherits them.
 */
export interface PluginModel {
  /** The plugin's name. */
  name: string;

  /** Its `display_name`. */
  display_name: string | null;

  /** Its `version`, `0.1.0` when its note states none. */
  version: string;

  /** Its `description`, a list of its skills when its note states none. */
  description: string;

  /** Its license, `UNLICENSED` when nothing states one. */
  license: string;

  /** The source repository's URL. */
  repository: string | null;

  /** The documentation's URL. */
  homepage: string | null;

  /**
   * Its author: an object with a `name`, and an `email` and a `url` when
   * stated.
   */
  author: unknown;

  /** Its `category`. */
  category: string | null;

  /** Its `keywords`. */
  keywords: string[];

  /**
   * Its harness blocks, by harness, with what it inherits. A key here
   * replaces the field of that name in that harness's manifest.
   */
  blocks: Record<string, Record<string, unknown>>;

  /** Its note, vault-relative. */
  source: string;

  /** The harnesses, of the document's, whose build carries it. */
  harnesses: Harness[];

  /** Its skills, in name order. */
  skills: ComponentModel[];

  /** Its commands, in name order. */
  commands: ComponentModel[];

  /**
   * The files at its pack's root that belong to no one component: its
   * compiled `references/`, then what is copied as is.
   */
  files: FileModel[];

  /** The files of the marketplace's `shared/` it uses, in path order. */
  shared: SharedFileModel[];
}

/** A skill, a command or an agent. */
export interface ComponentModel {
  /** What it is. */
  kind: EntityKind;

  /** Its source name, never prefixed. */
  name: string;

  /** Its `description`. */
  description: string;

  /** Its note, vault-relative. */
  source: string;

  /**
   * What the load resolved. `null` when it did not: no harness of the
   * document's carries this kind of component.
   */
  resolved: ResolvedModel | null;
}

/** What a load resolves of a component. */
export interface ResolvedModel {
  /**
   * Where its text lands in the pack: `skills/<name>/SKILL.md` or
   * `commands/<name>.md`.
   */
  path: string;

  /**
   * How each harness writes a call to it, such as `/craft:pr-review`.
   * Only the harnesses of the document's that carry it are keys.
   */
  invocations: Record<string, string>;

  /** Whether a user can call it. */
  user_invocable: boolean;

  /** Whether the model is barred from calling it on its own. */
  disable_model_invocation: boolean;

  /** The hint shown for its arguments, written or derived. */
  argument_hint: string | null;

  /** The arguments it takes, in order. */
  arguments: ArgumentModel[];

  /** The tools it may use without asking. */
  allowed_tools: string[];

  /** Its harness blocks, by harness, with what it inherits. */
  blocks: Record<string, Record<string, unknown>>;

  /** Its body, without frontmatter. */
  body: SegmentModel[];

  /** The files in its folder, in path order. */
  files: FileModel[];
}

/** One argument of a skill or a command. */
export interface ArgumentModel {
  /** Its name. */
  name: string;

  /** What it is for. */
  description: string | null;

  /** Whether the caller must give it. */
  required: boolean;

  /** The values it accepts. `null` means any. */
  values: string[] | null;

  /** The value used when the caller gives none. */
  default: string | null;
}

/** One piece of a body. The pieces in order are the whole text. */
export type SegmentModel =
  /** Markdown. */
  | {
      type: "text";
      /** The text. */
      text: string;
    }
  /** A link to a file in the same plugin. */
  | {
      type: "link";
      /** The linked component's or file's `path`. */
      path: string;
      /** The linked file, vault-relative. */
      source: string;
      /** The link text, as escaped Markdown. Empty for an `href`. */
      label: string;
      /**
       * What follows the path in the link, such as `#a-heading`. Empty for
       * none.
       */
      suffix: string;
      /** How the link is written. */
      form: LinkForm;
    }
  /**
   * A call to a skill or a command. The text around it holds the backticks
   * it is written in.
   */
  | {
      type: "call";
      /**
       * What it calls. That component's `invocations` say how each harness
       * writes it.
       */
      target: SkillId;
    }
  /** An embedded file as a fenced block. Nothing in it is a link or a call. */
  | {
      type: "literal";
      /** The block, fences included. */
      text: string;
    }
  /**
   * The location of a file in the installed plugin, which each harness
   * writes its own way.
   */
  | {
      type: "plugin_root";
      /** The `path` of the file it names. */
      path: string;
    };

/** How a link is written. */
export type LinkForm = "link" | "image" | "href";

/** A file a pack ships. */
export interface FileModel {
  /** Where it lands in the pack. */
  path: string;

  /** Whether it is executable. */
  executable: boolean;

  /**
   * Its text, frontmatter included, when it is Markdown a build compiles.
   * `null` for a file copied as is.
   */
  body: SegmentModel[] | null;
}

/** A file of the marketplace's `shared/` that a plugin uses. */
export interface SharedFileModel {
  /** The file, vault-relative. */
  source: string;

  /** The harnesses, of the document's, whose pack ships it. */
  harnesses: Harness[];

  /** Where it lands in the pack. */
  path: string;

  /** Whether it is executable. */
  executable: boolean;

  /**
   * Its text, frontmatter included, when it is Markdown a build compiles.
   * `null` for a file copied as is.
   */
  body: SegmentModel[] | null;
}

/**
 * The request each export deserializes, by the name JavaScript calls it.
 */
export interface WasmRequests {
  discoverComponents: DiscoverRequest;
  buildVault: VaultRequest;
  loadMarketplace: LoadRequest;
  loadModel: LoadRequest;
}

/**
 * The report each export serializes back.
 */
export interface WasmResponses {
  knownTargets: Harness[];
  parseRootFile: RootFile;
  discoverComponents: DiscoveryReport;
  buildVault: VaultReport;
  loadMarketplace: Marketplace;
  loadModel: MarketplaceModel;
}

/**
 * Exports with no JSON on either side, so nothing here can drift for them.
 */
export type WasmExportsWithoutJson = never;
