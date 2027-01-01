# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- `model::marketplace_model` and `model::load_marketplace_model` give a marketplace as a `MarketplaceModel`, a serializable document with a `schema_version`. It holds each plugin's resolved manifest fields, each component's body and Markdown files as segments, and how each harness calls each skill and command. `model::LinkForm` serializes.

## [0.53.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.52.0...tradecraft-core/v0.53.0) - 2026-12-30

### Added

- `/[[<p>:<s>]]` calls skill or command `<s>` of plugin `<p>`, for a name two plugins share.
- A build or check can cover one plugin. `BuildScope::Plugin { marketplace, plugin }` loads and checks the plugin's whole marketplace, then compares and writes only its pack for each harness and its entry in each marketplace manifest. A `VaultRequest` spells it with the new `plugin` key. `BuildScope::new` and `BuildScope::plugin`, `LoadedVault::plugin`, and the tokens `refusal::UNKNOWN_PLUGIN` and `refusal::AMBIGUOUS_PLUGIN` are added.

### Breaking

API:

- `owned_paths` takes the `LoadedVault` in place of its `RootFile`, and returns `(Harness, String)` pairs.
- `LoadRequest` holds `marketplace: Option<String>` in place of `scope`: a load reads a whole marketplace. Its JSON shape is unchanged.
- `BuildScope` no longer converts from and to `Option<String>`. Use `BuildScope::new`.
- `settings::REFUSED_BUILD_KEYS`, `settings::V1_ROOT_KEYS` and `keys::REFUSED_BLOCK_KEYS` are removed. `keys::REMOVED_KEYS` lists every removed key with where it is refused, and `keys::removed_key` looks one up.

### Changed

- The `skill-call-ambiguous` refusal gives the qualified call to each skill, and a `/[[call]]` that spells a path to a note is refused with the qualified call to write. The `literal-skill-call` refusal and the `link-not-call` warning give the qualified call when two plugins share the name.
- `yaml-splice` reads every note, `skillwright.md` and embedded note, in place of `serde_yaml`. It is the reader `bump` edits with. An ordinary note reads as before. What changes:
  - An unquoted number that would ship as another value, such as `12e4567`, `0123` or `.nan`, is refused with a message that says to quote it. `12e4567` and `0123` were read as text, and `.nan` and `.inf` were dropped.
  - `0b11` is text and not a number.
  - A custom tag, such as `!x value`, is ignored. It became a mapping with the tag as its key.
  - Two keys that read as one text, such as `1` and `'1'`, are refused. One of them was dropped.
  - A mapping with a comma as a value inside a one-line list, such as `[pre: {cmd: a, args: b}]`, is refused. Write the list over several lines.
  - `skillwright.md` is refused as a whole when any key in it is a list or a mapping.
- A skill's `agents/openai.yaml` quotes with `"` and indents lists by two more spaces. Its values are the same.

### Fixed

- A link to a file whose path has parentheses that do not balance, such as `1) intro.md`, has them percent-encoded. The link ended early.

## [0.52.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.51.0...tradecraft-core/v0.52.0) - 2026-12-25

### Added

- `marketplaces/<m>/shared/` holds files several plugins use, in `references/`, `scripts/` and `assets/`. A component, a plugin's own reference or a hook links, embeds or names one as if it were the plugin's own, and each pack that uses it gets a copy. `model::Plugin::shared` lists them as `model::SharedFile`, `model::Resolved::shared` holds the ones a component uses, and `LayoutFile::is_marketplace_shared`, `SharedDir::as_str` and `layout::SHARED_DIR` are added. ([#156](https://github.com/osdlc/skillwright/issues/156))
- Two warnings about a plain relative path in a shipped Markdown file: `path-not-shipped`, for one under `scripts/`, `references/`, `assets/` or `./` that names no file there, and `path-outside-plugin`, for one whose `..` segments climb out of the plugin. ([#147](https://github.com/osdlc/skillwright/issues/147))
- A skill's `codex:` block takes `interface`, `policy` and `dependencies`, and a build writes them to the skill's `agents/openai.yaml` in the Codex pack. `harness::profile::SkillSidecar` and `PluginPolicy::skill_sidecar` are added. The refusal of an `agents/` folder in a skill names the block. ([#167](https://github.com/osdlc/skillwright/issues/167))
- `plan_scanned(vfs, &loaded, &scan, &options)` is `plan` over a scan the caller already made. ([#141](https://github.com/osdlc/skillwright/issues/141))

### Fixed

- A call in a plugin's shared `references/` follows `naming: bare`. It was written with the plugin prefix, which names no skill there.
- A warning about a file in `marketplaces/<m>/shared/` is reported once, not once for each plugin that uses the file.
- A Markdown link after a `<!--` that opens no comment, such as one in code, is checked and rewritten. The link was taken to be in a comment, and shipped as written.

### Breaking

API:

- `CoreError::Refused` is `{ token, message }`. The token is a `refusal::Token`, and the new `refusal` module lists every one. `CoreError::token()`, `detail()` and `reason()` read a refusal without parsing its message.
- `CoreError::RootNotFound` is removed.
- `CoreError::malformed` is renamed `unreadable` and refuses with `unreadable-note`.
- `MarketplaceRefusal` has `token` and `detail` in place of `error`.
- `MISSING_DESCRIPTION_REASON`, `PATH_COLLISION_REASON` and `layout::LAYOUT_REASON` are removed. Use `refusal::MISSING_DESCRIPTION`, `refusal::PATH_COLLISION` and `refusal::LAYOUT`.
- A note that is not UTF-8 is refused with `unreadable-note` (`CoreError::Refused`), not reported as `CoreError::Io`.
- `read_vault_note` refuses a skill, agent or command note with no `description` as `missing-description` (`CoreError::Refused`), not `CoreError::Io`.
- `Harness` is added, one enum for the four harnesses, with `ALL`, `as_str`, `parse`, `profile`, `format` and `pack_manifest`. `PluginDialect`, `keys::HARNESS_BLOCKS`, `PROFILES`, the `CLAUDE`, `CODEX`, `CURSOR` and `PI` rows, `profile_named`, `with_plugin_format`, `HarnessProfile::name`, `PluginPolicy::dialect` and the `harness::translator::{Claude, Codex, Cursor, Pi}` structs are removed. `KNOWN_TARGETS` is a `&[Harness]`.
- `HarnessProfile::{format, owned_paths, split_pack, accepted_override_keys, block_keys}` are removed. Use `Harness::format`.
- `PluginFormat` holds `policy: &'static PluginPolicy` and the facts resolved from it, in place of a copy of each policy field. `PluginFormat::carries(kind)` says whether a pack has a place for a member of that kind.
- `ExportUnit`'s `root`, `model::Plugin::bare_on` and `model::Call::bare_on` hold `Harness`, and `owned_paths` returns `(Harness, &str)` pairs. `marketplace_manifest_path`, `plugin_manifest_path` and `packs_path` are removed; use `Harness::format`.
- The `projection` module is no longer public.
- `refusal::UNKNOWN_TARGET` is removed. No refusal used it.
- `BuildScope` is added: the whole vault or one marketplace. `LoadRequest` and `VaultRequest` hold it as `scope`, in place of `marketplace`, and `load_vault` takes a `&BuildScope`. `VaultRequest`'s `harnesses`, `mode` and `compare_with` move to `options`, a `BuildOptions`. The JSON shape of both requests is unchanged.
- `LoadedVault::vault_request` is removed; use `VaultRequest::for_marketplace`. `model::load_in` and `model::load::Index` are removed.
- `DiscoveredComponent` holds `position: Position` in place of `name`, `kind`, `plugin` and `marketplace`, and loses `folder()`. `Position` serializes with its variant as `at`.
- `Component`'s `kind`, `name` and `path` are methods that read its `discovered` note. `resolve_body` takes no `kind`.
- `compile::IndexedSkill` is removed: `SkillIndex` holds `SkillId`, which `SkillId::of` builds from a `DiscoveredComponent`.
- `plan(vfs, &loaded, &options)` is added. It returns a `VaultPlan`, with `outcomes()`, `report()` and `commit(vfs)`; `build_vault` calls all three. A `VaultReport` converts from `outcomes()`. `BuildOptions` and `VaultPlan` are exported at the root.
- `UnitStatus` changes (see Changed), and `UnitStatus::as_str` is removed. `ExportUnit::NotCarried`'s `kind` is an `EntityKind`.
- `compile::Closure`, `CompiledNote::closures` and `model::Resolved::closures` are removed. Nothing read them.
- `export::{published_skill_name, rendered_skill_call}` move to `harness`, and `export` no longer re-exports `SkillNaming` and `CliInvocation`.
- Renamed: `published_skill_name` to `shipped_skill_name` (at the root too), `harness::CliInvocation` to `RootPathStyle`, `PluginPolicy::cli_invocation` to `root_path_style`, `settings::REFUSED_ROOT_KEYS` to `V1_ROOT_KEYS`, and the `destination` field of `compile::CallSite` and `model::Call` to `written`.
- The `vault` module is renamed `note`, and `skill::split_frontmatter` moves into it. `paths::{BuildScope, LoadedVault, VaultMarketplace, dist_dir, load_vault, read_root_file}` move to `model::vault`, and `status::VersionBumpSuggestion` to `export`. The `skill` and `status` modules are removed. The root re-exports are unchanged.
- The `semver` module and the root `BumpLevel`, `next_version` and `parse_semver` are removed. Only `skillwright bump` used them, and it holds them now.
- The `paths` module and the root `resolve_path` are removed. They were the CLI's path helpers, and the CLI holds what it uses.
- `CoreError` is `Clone`: `CoreError::Io`'s `source` is an `Arc<std::io::Error>`.
- `CallContext::warnings` is removed. `resolve_body` appends what the compile warned about to a `warnings` argument.

### Changed

- A link, embed or name that only another plugin's `references/`, `scripts/` or `assets/` holds is refused with an error that names the file and says to move it to `shared/`.
- Messages say "vault root" in place of "corpus root".
- A name that is not a harness is refused one way, in a request and in `build.harnesses`: `` `<name>` is not a harness. The harnesses are `claude`, `codex`, `cursor` and `pi` ``, with `unknown-harness` on a request. Of several unknown names, the first is named.
- `UnitStatus` is `Same` or `Differs` in place of `Ok`, `Drift`, `Written` and `Unchanged`. A report's `mode` gives the verb: a check reads `same` as ok and `differs` as drift, a build reads them as unchanged and written.
- When the host cannot resolve the marketplace folder, or a folder the walk is inside, while checking a symlink, `read_layout` refuses with `unsafe-path` in place of an `Io` error.
- `VaultPlan::commit` re-reads each `dist/<m>/` and refuses with the new `output-changed` token, writing nothing, when an owned path changed since `plan` read it. A build that rendered again after its prompt had the same protection.

## [0.51.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.50.2...tradecraft-core/v0.51.0) - 2026-12-08

### Breaking

API:

- `read_vault_skill`, `vfs::{Clock, FixedClock, PlannedOp, PreviewVfs}`, the root `PlannedOp` and `PreviewVfs`, `StaleKind::as_str`, `Extensions::blocks`, `Closure::unresolved` and `IndexedSkill::shipped` are removed.
- `harness::{TreeFile, FileSource}` are removed, and `FileTree` is no longer public. `FileTree::files` holds `vfs::PreviewWrite`.
- `projection::{project_skill_reporting, redundant_override_keys, RedundantOverride}` and `FileTree::redundant_overrides` are removed. `project_skill` and `project_command` take `&[RuntimeId]` and `project_plugin_hooks` takes a `RuntimeId`, not runtime names.
- `CallContext::{render, target, record}` and `Component::content` are removed. `Resolved::content` and `resolve_body`'s return type change.
- `compile_note`, `CompileSource`, `CompiledNote`, `compile::Recorded` and `compile::CallSite` are no longer public. A compile now writes each call, link, inlined file and plugin-root path as a mark that only the crate decodes. Compile a component with `model::resolve_body`, which returns the decoded segments.
- `PluginPolicy::{skills_dir, user_skills_dir, hooks_manifest_entry}`, `PluginFormat::{user_skills_dir, hooks_manifest_entry}` and `HarnessProfile::declaration` are removed. `PluginFormat::skills_dir` is a `String`, `HarnessProfile::runtime` is a `RuntimeId` and `Marketplace::folder` is a `String`.
- `keys::field_reference` is no longer public.
- `vfs::Vfs` is vfs-seam 0.3's trait: an implementation adds `write_if` and
  `write_if_guarantee`. `vfs` re-exports `Expect`, `WriteOutcome`,
  `WriteIfGuarantee` and `write_if_by_check` for that.

### Changed

- `bump` reads a note's frontmatter with yaml-splice 0.5: a repeated key, or
  a collection used as a key, is refused as `frontmatter-read`.
- Indented code, `<pre>`, `<script>`, `<style>` and `<textarea>` blocks,
  inline and display math, and autolinks are code: a wiki link, embed, call,
  Markdown link or hand-written call in them ships as written, as in a fence.
  Math is the exception for a hand-written call, because `$` is also Codex's
  call sigil: a `$…$` span hides no call.
- A `[[` beside a Markdown link is left to markdown-link, which already
  reads `[[WIP] Fix](url)` and `[[Note](Note.md)]` as links. A `[[` before
  text that is not a link, such as `[[WIP] x](has space)`, is now a leftover.

### Dependencies

- yaml-splice 0.5 (was 0.3), markdown-link 0.12 (was 0.9), markdown-contract 0.5
  (was 0.4; only its `select` module is used, which did not change),
  vfs-seam 0.3 (was 0.2) and vfs-walk 0.3 (was 0.2).

## [0.50.2](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.50.1...tradecraft-core/v0.50.2) - 2026-11-28

## [0.50.1](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.50.0...tradecraft-core/v0.50.1) - 2026-11-12

- Depend on markdown-link 0.9, so an install builds one copy of it.

## [0.50.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.49.1...tradecraft-core/v0.50.0) - 2026-11-12

0.49.1 shipped these changes by mistake under a patch version and was yanked.

### Breaking

API:

- The core reads one fixed vault layout (structure v2) and builds every marketplace into `<root>/dist/<m>/`. See skillwright's changelog for the vault rules.
- The modules `adopt`, `authoring`, `corpus`, `manifest`, `namespace`, `patterns`, `publish`, `scan` and `source_view` are removed, with everything they exported: publishing to a destination, adopting, status, the authoring edits, namespaces and folder patterns. `field_edit` keeps `read_version` and `set_version`. `layout` is added.
- The harness table holds only `claude`, `codex`, `cursor` and `pi`. The Amp, Antigravity, Copilot, OpenCode and portable rows, the `claude-code` and `codex-cli` spellings, `profile_for`, `canonical_target`, `kind_has_renderer`, `plugin_format_carries_commands` and `plugin_format_carries_hooks` are removed. `HarnessProfile::plugin` is a plain `PluginPolicy`; `plugin_format()`, `InstallCli` and `install_cli()` are removed.
- `harness::write_component`, `harness::Destination` and `harness::Layout` are removed. Every pack is written into a built marketplace.
- `ReasonToken`, `reason_token()`, `CoreError::Conflict` and `CoreError::SkillNotFound` are removed.
- `RootFile` holds `defaults: SharedDefaults` and `build`. `MarketplaceFields`, `parse_marketplace_note` and `VaultMarketplace::fields` are removed. `BuildSettings` loses `out`, `namespace`, `launcher_path`, `destinations`, `scan_locations`, `assets`, `hooks`, `exclude` and `patterns`; each is now a refused key.
- `build_vault` is the one public build and check entry point. `export_skills`, `ExportRequest`, `export_in`, `plan_in`, `ExportPlan` and `LoadedVault::export_request` are no longer public. `LoadedVault::vault_request` gives the request for one marketplace. `LoadRequest` and `DiscoverRequest` lose `out_root`, `skills_root`, `namespace`, `assets` and `hooks`. `VaultRequest` and `LoadRequest` refuse unknown keys. `HookSetting`, `HookFileSpec`, `AssetSetting`, `AssetSpec`, `DestinationSetting` and `FolderPatterns` are removed.
- `discover_roster` is removed. `DiscoveryWarning::is_error` no longer counts `path-collision`: a collision is always a refusal.
- `projection::project_agent` is removed: no pack holds an agent. The projection functions take only the four harnesses' runtime names, `claude-code`, `codex-cli`, `cursor` and `pi`.
- `EntityKind::Hook` is removed, with hook notes: `Plugin::hooks`, `Component::source` and `DiscoveredComponent::hook`. Hooks come from a plugin's `hooks/hooks.json`.
- `KindSource`, `ResolvedKind`, `KindHints` and `resolve_kind` are removed, with `DiscoveredComponent::kind_source` and `folder_kind`. The layout alone decides a note's kind.
- `layout::classify`, `walk::in_plugin_assets`, `folder_assets` and `EXCLUDED_BUNDLE_DIRECTORIES` are removed. `rewrite_sibling_paths` is removed.
- `model::Segment` gains `Literal` and `PluginRoot`. `SkillId` gains `kind`. A plain link to a skill is a `Link`, not a mention.
- `SkillId::plugin` and `IndexedSkill::plugin` are `String`, not `Option<String>`: every component sits in a plugin. A call id is always `plugin:name`.
- The `model` types no longer implement `Serialize`, except `Asset` and `SkillId`. `SkillContent`, `SkillProjection`, `VaultNote` and `VaultFrontmatter` no longer implement `Serialize` or `Deserialize`.
- `Closure::hash` is removed.
- `VaultNote` holds `content: SkillContent` in place of `projection`; the build reads a note's folder in the compile pass only. `compile_projection`, `vault::bundle_root`, `related_of`, `RelatedSplit` and `SkillSource` are removed, and `CallContext::skills` is a `&SkillIndex`. `model::read_notes` is removed; call `discover::discover_in`. `ContainerIdentity::is_silent`, `Marketplace::skill_at`, `Layout::links_into_never_ship` and `HarnessProfile::agent_override_keys` are removed.
- `owned_paths` takes the parsed `RootFile` and a request's `harnesses`, and reads nothing.
- `Shape` gains `Words`, `AgentTools`, `Hint` and `Flag`, the types the check already took for `allowed-tools`, `tools`, `argument-hint`, `user-invocable` and `disable-model-invocation`. `Shape` is an exhaustive public enum, so a match on it needs the new arms.
- `Shape::StringMap` is renamed `Shape::Mapping`, and accepts any mapping, as `metadata` always did.
- `tools` is two `KEYS` rows: `Words` on a skill and a command, `AgentTools` on an agent.
- `settings::MARKETPLACE_KEYS` is removed. `settings::marketplace_keys()` yields the key table's marketplace rows, less the harness blocks, in table order.
- `PluginPolicy` gains `naming_choice` and `agent_only_overrides`. `PluginFormat` gains the same two fields and a private one, so neither can be built with a struct literal outside the crate.
- `LoadRequest::config` is removed, and `new` takes only the vault root. The core reads the root file's shared defaults and `build.harnesses` from `skillwright.md` itself; a request that names `defaults` or `config` is refused. `MarketplaceConfig`, `PluginOverrides`, `Cascade`, `HarnessTranslator` and `translator_for` are no longer public. `RootFile::to_config`, `settings::root_file_config` and `ContainerIdentity::check_read_by` are removed. The root file is the one channel besides the notes: a host cannot set a plugin's `version` or a marketplace's `owner`.
- A request's `harnesses` replaces the root file's `build.harnesses` for that run, and may name a harness the root file leaves out. The root file's list is only the default.
- `MarketplaceInputs`, `marketplace_inputs` and `LoadedVault::inputs` are removed.
- A container's identity fields (`owner`, `author`, `display_name`, `license`, `keywords`, `category`, `version`, `repository`, `homepage`) live in `ContainerIdentity`. `ContainerIdentity` gains `fill_unset_from` and `overlay`, and every inheritance step goes through them and the key table. `keys::identity_keys` is added: the key table's rows a container's identity holds. ([#75](https://github.com/osdlc/skillwright/issues/75))
- An unset identity field is left out of the JSON instead of written as `null`. This holds for every component's `identity` in a `DiscoveryReport`, so a skill's is `{}`. In the generated TS, `ContainerIdentity`'s fields are optional (`display_name?: string`, not `display_name: string | null`). ([#75](https://github.com/osdlc/skillwright/issues/75))

Behaviour:

- Links resolve inside their plugin. A link that leaves it, reaches a never-ship folder or names nothing is an error. A plain `[[skill]]` is a file link with a warning.
- A call names a skill or command of the marketplace. A shared name, a fragment and a call to an agent are errors. Code spans and fenced blocks are literal. A hand-written call string in prose is an error. `\[[x]]` ships as `[[x]]`.
- An embed of a text file ships as a fenced code block. An embed of a binary file is refused.
- `${PLUGIN_ROOT}/<path>` is checked against what each pack ships and written per harness. `${CLAUDE_PLUGIN_ROOT}` in a note or a hooks file is an error.
- Cursor names a plugin's skill `<p>-<s>` by default. `cursor: {naming: bare}` keeps plain names.
- A plugin's `references/`, `scripts/` and `assets/` ship under their own names. The Cursor pack ships no hooks for now, and packs no longer ship `hooks/gap-report.json`.
- `targets` is removed, with `VaultFrontmatter::targets`, `DiscoveredComponent::targets`, `SharedDefaults::targets`, `model::Plugin::targets`, `model::Component::targets` and `model::Call::targets`. A note or root file that sets it is refused. `Plugin::carried_by` loses its harness argument, and `resolve_body` loses its index argument. The `unknown-target` refusal is gone. `name` is refused on every note, and a prefixed key such as `sw-version` is an unknown key.
- The build's internal marks are the noncharacters U+FDD0 to U+FDD2, not private-use code points, so private-use text such as icon-font glyphs ships unchanged. A Markdown body or embedded file that holds one of them is refused (`noncharacter`).

### Added

- `build_vault`, with `VaultRequest`, `VaultReport` and `MarketplaceReport`: every marketplace of a vault, or the one `marketplace` names, planned, then all written or none. A failed swap rolls back every marketplace already swapped. A check returns every marketplace's report, and lists each marketplace that refused in `VaultReport::refused` (`MarketplaceRefusal`). `VaultRequest::compare_with` has a check of one marketplace compare with another built folder in place of `dist/<m>/`. `read_root_file` is added.
- `cursor: {naming: bare | prefixed}` on a marketplace or a plugin. The default is `prefixed`: a plugin's Cursor skills are `<plugin>-<skill>`, in their folders, their frontmatter `name` and every call to them. The plugin's value overrides the marketplace's.
- `load_vault` normalizes its root.
- A Cursor catalog entry in `.cursor-plugin/marketplace.json` carries the plugin's `displayName`, right after `name`: its `cursor.displayName`, else its `display_name`. It is absent when neither is set.
- `HarnessProfile::block_keys(kind)`: the keys a harness's block accepts on a note of `kind`. The check, the field reference, the cascade and the manifest merge all read it.
- `keys::check_shape` and `keys::ShapeRefusal`: one shape check for a key of ours, shared by a note's read and the root file's.

### Changed

- The field reference states the types the check accepts. Its harness block lists drop the keys the check warns on, such as `permissionMode` on a `claude:` plugin or marketplace and `description` and `version` on a `codex:`, `cursor:` or `pi:` marketplace. Its component line reads "Skill and command", followed by "Agent: not checked.". It also lists, per harness, the block keys a plugin keeps from its skills and commands and a marketplace keeps from its plugins.
- A cross-plugin name collision on Cursor or Pi names both notes, the published name, the harness and the `<harness>.naming` setting that prefixed the name. The token stays `path-collision`.
- The root file refuses a value of the wrong shape with the note's words, naming the key, such as "`version` is not a string: it is a number". Some refusals named `marketplace fields` before.
- A marketplace block passes down to each plugin only the keys a plugin block reads. Other keys were never merged, so no output changes.

## [0.49.1](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.49.0...tradecraft-core/v0.49.1) - 2026-11-10

### Added

- `workspace_file(dir)` is public and re-exported: where the workspace file above a marketplace folder would be, without reading it.
- The `\[[` escape. A `[[` or `![[` right after an odd run of `\` is neither a link nor a leftover: `compile_note` ships it as written, backslash included, which CommonMark renders as `[[`. Every `unresolved-syntax` refusal of a `[[` that is not a link now ends `; write \[[ to keep the brackets as text`. ([#47](https://github.com/osdlc/skillwright/issues/47))

### Changed

- `\[[note]]` is no longer a link. It compiled to `\[note.md](…)`, which is broken Markdown; it now ships as written. ([#47](https://github.com/osdlc/skillwright/issues/47))
- Under a namespace, a prefixed or nested identity key that the note's kind does not read, such as `sw-owner` on a plugin or `sw-keywords` on a marketplace, now warns as unknown. It was read and then ignored (a `null` or blank value was refused). A bare spelling already warned. ([#75](https://github.com/osdlc/skillwright/issues/75))
- Deserializing a `MarketplaceConfig` or `MarketplaceFields` with `keywords` or `category`, or a `PluginOverrides` with `owner`, is an error naming the key and the level. `export_skills` refuses the same keys on a config built in code, as `refused: unknown-override-key`. These keys were never read. ([#75](https://github.com/osdlc/skillwright/issues/75))
- `RootFile::inherit` asks the key table whether `targets` and each harness block inherit, as it does for the identity fields. Today every one does, so no output changes. ([#75](https://github.com/osdlc/skillwright/issues/75))

### Fixed

- A plain `[[s]]` to the skill being compiled names the skill, as a link to any other skill does, in its entry, in a note embedded into it, in a file in its bundle and in a vault note it links in. It compiled to a link to `SKILL.md`, and for a `<s>/SKILL.md` skill to the bare text `s`, recorded unresolved. With an implicit `CallContext` it now goes through the `render` closure with `mention: true`; in a recording compile it is a `CallSite` and so a `Segment::Call`. Its id is in that file's `Closure::calls`, so renaming the skill or its plugin changes the hash; `related_of` does not list it in `calls`. A self-link with a `#fragment` stays a link to the heading in `SKILL.md`, and for a `<s>/SKILL.md` skill `[[s#Steps]]` now resolves to it. Output changes for every skill with a self-link. ([#53](https://github.com/osdlc/skillwright/issues/53))
- `compile_note` reads a resource's frontmatter as YAML when it checks for links. A string key or value holding a live link or embed, such as `related: "[[other]]"`, is refused `unresolved-syntax` with a message saying that frontmatter ships as written and to move the link into the body. YAML structure such as `tags: [[a]]` passes; it was refused, while `matrix: [[1, 2], [3]]` passed. Frontmatter that does not parse as YAML is not checked. ([#47](https://github.com/osdlc/skillwright/issues/47))

## [0.49.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.48.0...tradecraft-core/v0.49.0) - 2026-11-10

### Added

- `ReasonToken::InvalidName` (`invalid-name`), in `ReasonToken::REFUSALS` and the generated TS `ReasonToken`, with `INVALID_NAME_REASON`. A skill, command or agent that states no `name` and whose file name gives an empty one or one over 64 characters is refused with it by `load`, `export_skills`, `load_component`, `load_plugin` and so `publish_skill`. A scan lists the note, with an `invalid-name` entry in `DiscoveryReport::warnings`, where it skipped it as `unreadable-note`. `DiscoveryWarning::is_error` is true for it.
- `DiscoveredComponent::invalid_name`: why a member's derived name is not admitted.
- `refuse_invalid_names(components)`: the `invalid-name` refusal for the members named.
- `render_plugin_manifest` writes a Cursor `displayName` from the plugin's `display_name`. A `cursor.displayName` block key still wins.

### Fixed

- Compile resolves a bare link that matches several files to the one match under the linking file's folder, compared without case, as `markdown-link`'s `prefer_in_folder` and so a rename read it. With none there, or several, it is still `refused: link-ambiguous`; several names only those. Every match was refused before.
- The Codex pack manifest carries `repository` and `homepage`, inherited as for the other dialects. Codex's `PluginFormat::manifest_fields` lists both, so a `codex` block may set them.
- The Pi `package.json` carries the plugin's `keywords`, with `pi-package` added when it is missing. A `pi.keywords` block key replaces the whole list.

## [0.48.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.47.0...tradecraft-core/v0.48.0) - 2026-11-10

### Breaking

Behaviour:

- A skill, command or agent with a `name` and no `description` is refused with `refused: missing-description`. `load`, `export_skills` (build and check), `load_component`, `load_plugin` and so `publish_skill` refuse it, on its own or in its pack, and nothing is written. They published it with the filler "No description provided." before. A scan still lists the note, now with an empty description, and its `missing-description` entry in `DiscoveryReport::warnings` says build and publish refuse it.
- A plugin or marketplace note with a `name` and no `description` is read like one with neither: no filler and no warning. Its manifest description is the configured one, or the default (`Skills: <names>.` for a plugin). A hook with a `name` alone no longer warns.

API:

- Removed `MISSING_DESCRIPTION`, `DiscoveredComponent::description_filled` and `Cascade::configured`. A serialized `DiscoveredComponent` has no `description_filled` key.
- Removed `MarketplaceConfig::require_descriptions` and `BuildSettings::require_descriptions`. The refusal is always on. A root file's `build.require_descriptions` is now an unknown key: it warns and is ignored.

### Added

- `refuse_undescribed(paths)`: the `missing-description` refusal for the notes named.
- `DiscoveredComponent::lacks_description`: a skill, command or agent with no description.
- `DiscoveryWarning::is_error`: whether a build refuses the note a warning names (`missing-description` or `path-collision`).
- `ReasonToken::MissingDescription` (`missing-description`). It is in `ReasonToken::REFUSALS` and the generated TS `ReasonToken`.

### Fixed

- `publish_skill` refuses the vault's root `skillwright.md` with `refused: no-renderer`, as it does a marketplace note. It wrote the root file out as a skill, with a filler description and its `build` block under `metadata:`. A note outside every kind folder still publishes by path.

## [0.47.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.46.0...tradecraft-core/v0.47.0) - 2026-11-09

### Breaking

Behaviour:

- In a workspace, `build.exclude` works like nested `.gitignore` files. Each glob reads from the folder of the `skillwright.md` it is written in, and a member's exclusions add to the workspace's instead of replacing them. Before, a member with its own `exclude` lost the workspace's, and a workspace glob was read from each member's folder. So workspace `exclude: ['**/secrets/**']` and member `exclude: ['drafts/**']` now leave out both. A workspace glob `secrets/**` now means `<workspace>/secrets/**`; to reach each member's `secrets/`, write `**/secrets/**` or `marketplaces/*/secrets/**`. A member's glob never reaches a sibling, and a member's `exclude` can no longer drop a workspace glob: narrow the workspace glob instead, such as `marketplaces/other/secrets/**`. `publish_skill`'s `excluded-note` refusal names the file whose glob excluded the note (`skillwright.md` or `../../skillwright.md`). `Patterns::load` and everything that asks it (build, discovery, status, publish, links) follow the new rule. `RootFile::inherit` no longer copies `build.exclude`. `build.patterns` inherits as before. Experimental.
- `publish_skill`, `status_of`, `Cascade::above`, `discover_components`, `discover_roster`, `load` and `load_plugin` refuse with `refused: malformed-root-file` when the root file, or a workspace file above it, cannot say what it excludes: its frontmatter is not a YAML mapping, or its `workspace`, `build`, `build.exclude` or `build.patterns` has the wrong shape. They read such a file as excluding nothing before, so a note `build.exclude` excludes was published and listed. A bad value in any other key, such as `repository: example`, does not refuse them; the verbs that read that value, such as a build, still do. `export_skills` already refused. `source_view` hides nothing for such a file and leaves the refusal to the scan or build that reads through it.
- `load_marketplace` refuses a root file or workspace file it cannot read, whether its frontmatter is not YAML or a key holds a bad value, as `refused: malformed-root-file`, not `refused: root-file`. A build already used `malformed-root-file` for the same file, so one bad file now has one token.

API:

- `vault_config` returns `Result<MarketplaceConfig, CoreError>`. It refuses with `refused: malformed-root-file` when the root file, or a workspace file above it, cannot say what it excludes, as the scan it configures does. It ignored such a workspace file before, so a member silently lost the workspace's namespace, targets, blocks and exclusions. A bad value in another key still gives the default config, or leaves the workspace file out, as before: a build says what is wrong with it. The wasm `discoverComponents` throws when the vault's root file or workspace file cannot say what it excludes.
- Removed `Patterns::read`, which read a malformed root file as empty. Use `Patterns::load`, which refuses it.
- `VaultFrontmatter::overrides` is renamed `blocks`, the name `DiscoveredComponent`, `MarketplaceConfig` and `MarketplaceFields` use for the same harness blocks. `PluginOverrides` keeps its name. The serialized form changes too: a serialized `VaultFrontmatter` or `VaultNote` has a `blocks` key where it had `overrides`, and no `unknown_ours` key.
- Removed `authoring::MARKETPLACES_DIR`. Use `WORKSPACE_DIR` (`paths::WORKSPACE_DIR`), which holds the same `marketplaces`.
- Removed `keys::is_skillwright_key`. Ask `keys::is_owned` for each of `EntityKind::ALL` instead.
- Removed `VaultFrontmatter::unknown_ours`. Nothing read it. A prefixed key this build does not model is still consumed, and `VaultFrontmatter::unknown` still lists it.

### Added

- `patterns::workspace_exclude_warnings(vfs, workspace_root)`: an `unmatched-glob` warning, once and of the workspace file, for each workspace `build.exclude` glob that matches nothing in the workspace's marketplaces. A member's build checks a workspace glob only to say when it would have matched there under the old rule, with how to rewrite it.
- `ReasonToken::MalformedRootFile` (`malformed-root-file`), the token of a refusal for a root file or workspace file that cannot be read. It is in `ReasonToken::REFUSALS` and the generated TS `ReasonToken`.
- `is_marketplace_entry(path)`: whether a vault-relative path is a marketplace's entry note, exactly `marketplaces/<m>/skillwright.md`. A host that moves notes uses it to tell a marketplace's entry from a bundle named `skillwright`.
- `EntityKind::ALL`: every kind.
- `model::marketplaces_in`: the marketplace folders a scan holds. The CLI's `bump` and `status` use it in place of their own copy.

### Fixed

- A scan never places the vault's own `skillwright.md` as a note. With a pattern that matches the vault root, such as `build.patterns.skills: "*"`, it was read as a skill.
- `container_members` and so `plan_delete_component` leave a plugin's `assets/` files out of its members. They were counted, so deleting a plugin whose folder held only assets was refused.
- A scan of a skills root below the vault, as in `discover_components` with a `content_root`, reads the vault's root file for its patterns. It read a `skillwright.md` at the skills root as if it were the root file, and refused if that file did not parse.
- `publish_skill` and `Cascade::above` of a note outside `marketplaces/` no longer refuse on a duplicate name inside a marketplace: they scan `marketplaces/` to count the marketplaces as a build does, and a duplicate is a warning there. A symlink or a folder that cannot be listed under `marketplaces/` still refuses them, as it refuses a build, because without the count the note cannot know which `targets` apply.

## [0.46.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.45.0...tradecraft-core/v0.46.0) - 2026-11-08

### Breaking

Behaviour:

- The `removed-key` refusal is gone. `VaultFrontmatter::take_from` no longer refuses `kind`, `plugin`, their prefixed spellings, or, with no namespace, an `sw-` spelling or `sw:` block of a skillwright key. Each is an ordinary unknown key and warns `unknown-key`.
- `parse_root_file` no longer refuses a top-level `bump` or `build.shim_target`. Each is an ordinary unknown key: it warns and is ignored.
- The vault scan no longer gives a `marketplaces/<m>/<m>.md` note its own refusal pointing to `marketplaces/<m>/skillwright.md`. It is read like any other file at that path: skipped as a stray note if it declares a `description`, otherwise ignored.
- An adopted skill's carried `kind` or `plugin` key stays in its frontmatter instead of moving under `metadata:`.

API:

- Removed `REMOVED` (and `keys::REMOVED`), `keys::legacy_key`, `keys::legacy_block`, `keys::MIGRATING_GUIDE`, `fix_adopt_hashes`, `AdoptHashFix` and `AdoptHashStatus`.

## [0.45.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.44.0...tradecraft-core/v0.45.0) - 2026-11-07

### Breaking

Behaviour:

- A value of the wrong kind is refused as `refused: malformed: <path>: <what>`, naming the key and the kind it must be. This covers a spec key on a skill, agent or command, a key a harness reads in any harness block of a skill, command, plugin or marketplace, and a skillwright key of the wrong shape. 0.44.0 checked only a block's `metadata`, and a skill's block only for the target being built. It carried a bad spec key under `metadata:`. The vault reader, `load`, `load_plugin`, `export_skills` and `publish_skill` all refuse. Every block that can ship is checked, whichever harnesses are selected. An agent's blocks are not checked, because they never ship.
- The vault scan makes the same checks, so such a note is a `SkippedNote` with reason `malformed`. The root file's own blocks are checked too, and a bad one is a `SkippedNote` for `skillwright.md`. A note whose only opt-in key is the wrong kind, such as `description: 2048`, is refused, not passed by as an ordinary note.
- An agent's `tools` must be a string, a list of strings or a mapping of tool names, and `temperature` must be a number.
- A spec key or a block key set to nothing is dropped, bare or in any harness block, including a container's. 0.44.0 carried it as `null`. It does not clear a value the note inherits from a container. A key set to nothing that no harness reads still warns `unknown-key`.
- Errors that 0.44.0 gave other forms now use `malformed`. A wrong-shape skillwright key was `CoreError::Io` (`reading <path>: …`) and is now `CoreError::Refused`. A container block `metadata` that is not a mapping was `refused: malformed-block`, and a skill's or command's block `metadata` that is not a mapping was `CoreError::Io`. A `match` on these must look for the new form.
- `load` and `load_plugin` fail with `refused: malformed`, not `unreadable-note`, when every skipped note holds a value of the wrong kind, and say so in the text.

API:

- `publish::overrides_for` takes the note's `EntityKind` in place of a target name. It folds and checks every block, and returns them all.
- `SkippedNote::detail` is the prose after the reason token, no longer the whole error. Use `SkippedNote::sentence` for the token and the prose together.

### Added

- `ReasonToken::Malformed` (`malformed`), and `CoreError::wrong_kind(path, message)`, which refuses with it.
- `SkippedNote::sentence`.

### Fixed

- The vault reader reads Claude Code's lenient forms, bare and in blocks, and turns each into the plain form every harness reads: an `allowed-tools` string separated by commas, a boolean written `yes`, `no`, `on`, `off`, `1` or `0` in any case and quoted or not, and an unquoted `argument-hint: [issue-number]`, which YAML reads as a list.
- `load`, `load_plugin` and `publish_skill` check the root config's and plugin notes' blocks before a member inherits them, so a refusal names the container. `publish_skill` did not check them before.

## [0.44.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.43.0...tradecraft-core/v0.44.0) - 2026-11-07

This release carries the core of skillwright's new vault structure. For the vault side, see the [migration guide](https://github.com/osdlc/skillwright/blob/tradecraft-core/v0.44.0/docs/guide/migrating.md). For the library side, see [Load a vault and build it](https://github.com/osdlc/skillwright/blob/tradecraft-core/v0.44.0/packages/rust/tradecraft-core/README.md#load-a-vault-and-build-it) and [Stability](https://github.com/osdlc/skillwright/blob/tradecraft-core/v0.44.0/packages/rust/tradecraft-core/README.md#stability).

### Breaking

Behaviour:

- `Namespace::default()` is bare, so frontmatter keys are `version`, not `sw-version`. Pass `Namespace::sw()` to read the prefixed forms. `Namespace::DEFAULT_STEM` is removed. A `sw-<key>` spelling of a key the core owns is refused as `removed-key` on a bare vault.
- `Namespace::new` refuses a stem that claims a key a renderer reads, such as `model`, `context` or `user` (from `user-invocable`), with `StemProblem::ClaimsPublishedKey`. `Namespace::PUBLISHED_KEYS` lists those keys.
- `project_agent` refuses an agent that sets both `tools` and `allowed-tools` (`conflicting-keys`), and a `tools` that names no tool (`malformed-tools`). For Claude Code it also refuses a `tools` that is not a list or a string of names (`malformed-tools`).
- `kind`, `plugin`, `sw-kind` and `sw-plugin` are refused: the folder decides both. `sw-overrides` is replaced by `claude:`, `codex:`, `cursor:` and `pi:` blocks, which `export_skills` now applies too. Only those four harnesses have blocks.
- A note's `author`, `license`, `repository`, `homepage`, `targets` and harness blocks inherit from the nearest container on every path, so a publish can stop writing to a harness its containers exclude. A plugin's `author` no longer falls back to `owner`.
- `marketplaces/<m>/skillwright.md` is the only marketplace note. A plugin note whose `name` differs from its folder is refused, and a `skillwright.md` directly in a kind folder is refused as a reserved name.
- A link or embed into a folder that never ships is refused as `excluded-link`.
- A plain `[[skill]]` renders as the skill's name, not a call. Write `/[[skill]]` for a call. The `implicit-skill-call` warning is gone.
- Codex, Cursor and Pi call a launcher by its path relative to the skill, and the per-skill shim is no longer written. The rewrite happens only when the plugin ships an asset at `launcher_path`. With no `launcher_path` the rewrite is off.
- Manifests drop `version` from Claude's marketplace entry and `author.url` and `owner.url` from Cursor's.

Types you build:

- These types are `#[non_exhaustive]`, so a struct literal no longer compiles outside the crate. Call `new` with the required inputs and set other fields on the value: `PublishRequest`, `StatusRequest`, `ExportRequest`, `LoadRequest`, `AdoptRequest`, `ComponentRequest`, `CompileSource`, `NewNote`, `AssetSpec`, `HookFileSpec`.
- Build these from `Default` and set their fields: `MarketplaceConfig`, `PluginOverrides`, `Placement`.
- Output types can no longer be built or destructured exhaustively: `ExportReport`, `PublishReport`, `PublishedFile`, `DiscoveryReport`, `DiscoveredComponent`, `DiscoveryWarning`, `SkippedNote`, `AdoptReport`, `AdoptedSkill`. Read them by field. `DiscoveryWarning::new` and `PublishedFile::new` build a line for a host's own report.
- A `match` on these enums needs a `_` arm: `CoreError`, `AuthoringOp`, `ExportUnit`, `UnitStatus`, `StaleKind`, `PublishStatus`, `PublishOutcome`, `PublishState`, `AdoptStatus`, `ReasonToken`, `StemProblem`.
- `Plugin`, `Call`, `CallSite`, `Pack`, `Closure`, `ContainerIdentity`, `VaultFrontmatter` and `PluginFormat` gain fields, so a struct literal of one needs them.

Removed or renamed:

- `MarketplaceConfig::shim_target` is now `launcher_path: Option<String>`, and `MarketplaceConfig::default_plugin` is removed. `Plugin.shim_target` is now `launcher`.
- `Segment::CliInvocation` is now `Segment::LauncherCall`, and `CliInvocation::SkillRelativeShim` is now `SkillRelativePath`. `DEFAULT_SHIM_TARGET` and `SHIM_RELATIVE_PATH` are removed.
- `status::UnitStatus` is now `PublishUnitStatus`, with no alias.
- `MarketplaceSettings`, `ProjectMarketplace`, `parse_project_marketplace` and `settings::PROJECT_FILE` are removed. Read a root file with `parse_root_file`, or load everything with `load_marketplace`.
- `export::root_trees` and `HarnessProfile::tree` are replaced by `owned_paths`.
- `authoring::DEFAULT_PLUGIN`, `AuthoringOp::RenamePlugin` and the `frontmatter` field of `AuthoringOp::Move` are removed. A plugin rename is an ordinary `Rename`.
- `KindSource::Frontmatter`, `StemProblem::Empty`, `VaultFrontmatter::kind`, `VaultFrontmatter`'s `declared_kind` and `plugin` fields, and `DiscoveredComponent::folder_plugin` are removed.

Changed signatures:

- `resolve_kind(hints)`, `load_component` takes a cascade and namespace, and `VaultFrontmatter::take_from` takes the kind.
- `HarnessProfile::split_pack(packs, relative)` is an associated function. `HarnessTranslator::published_name` takes the plugin, and `render_body` takes the skill's folder.
- `Closure::hash` no longer takes an owner, which is now the `owner` field. `override_states` takes the kind.

The wasm wrapper over this crate, `@osdlc/tradecraft-wasm`, is now `"private": true` and is no longer set up to publish, so 0.2.0 stays its last npm version. In the source, `UnitStatus` is `PublishUnitStatus`, and a bad namespace throws `InvalidNamespaceError`.

### Added

- `load_marketplace(&vfs, start, home)` finds the root file, folds in a workspace above it, and returns the merged settings and build inputs in one call. Its pieces are public: `find_root_file`, `workspace_above`, `marketplace_inputs`, `parse_root_file` and `root_file_config`.
- The `keys` module holds one key table per kind, and `keys::field_reference()` generates the [field reference](https://github.com/osdlc/skillwright/blob/tradecraft-core/v0.44.0/docs/reference/fields.md).
- `SourceView`, `source_view` and `VaultScope` read the vault as a run does, hiding generated output. `effective_config`, `effective_configs`, `vault_config`, `check_packs`, `packs_of` and `built_paths_for` are also new.
- The `patterns` module reads `build.patterns` and `build.exclude`, which are experimental.
- `RootFile` and `BuildSettings` are the types of a parsed `skillwright.md`. `MarketplaceConfig` and `PluginOverrides` gain `targets`, `repository`, `homepage` and `blocks`.
- `ReasonToken` gains `ExcludedNote`. The status enums gain `as_str`, and `CoreError` gains `variant_name` and `reason_token`.
- `StatusRequest`, `status_of`, `PublishState`, `PublishUnitStatus`, `LinkIndex` and `FieldValue` are re-exported at the crate root.
- Plain `[[skill]]` mentions are recorded with a `mention` flag on `Call` and `CallSite`.

### Fixed

- An agent's `tools` and a numeric `temperature` reach the published agent, and its other keys are carried. `tools` was dropped, so a Claude Code agent could use every tool.
- A command's `disable-model-invocation`, `user-invocable`, `context` and foreign keys are carried.
- `adopt` keeps a link to a folder as written, handles escaped brackets in link labels, keeps the bundle path in wikilinks, and refuses a bundle resource named `<name>.md` as `path-collision`.
- `[[v1.2 notes]]` resolves to `v1.2 notes.md`.
- A configured plugin or marketplace description is kept, and it satisfies `require_descriptions`.
- Plugin-prefixed skill names that meet across plugins are refused as `path-collision`.
- A vault or asset source inside a tree the build replaces is refused as `unsafe-root`, and a build replaces only the paths it owns.
- A rendered path that switches between file and directory rebuilds cleanly.
- Source hashes use the note a file was rendered from as owner, so a resource's own frontmatter edit is seen.
- An unresolved embed with a size alias shows the target name, and a stray `[[` no longer takes in the lines after it.
- Code mentions link relative to the linking file.
- Authoring plans read bundle shape the way discovery does and match `.MD` the same as `.md`.
- A hook timeout too large for milliseconds is refused, and version bumps no longer overflow.
- A `SKILL.md` at the scan root opens, a skill named `test`, `build` or `dist` is listed, and a blank skill name falls back to the folder name.
- The version-bump advice is given only for plugins.

## [0.43.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.42.0...tradecraft-core/v0.43.0) - 2026-11-05

### Other

- find what the walk cannot read first, then load the vault once
- edit no file in a dot-named folder; skip a folder it cannot list
- one ApplyError for the walk failure; one pass for a blank line
- a blank line with spaces or a CRLF ends a Markdown link search
- pass the walk's io error through; the refusing walk returns paths
- Discovery and compile use the walk and the link index, not a Corpus
- Review fixes: a Markdown link beside a [ is not a leftover; one link index per load
- one leftover merge, a body_start helper, skill_index takes the link index, no frontmatter index; fix doc links
- Load reads the skills source through markdown-corpus; refuse a [[ that is not a link
- move the prototype into a frozen alpha corpus
- fixes from review of the scanner move
- build wiki tokens in one place; code_token needs no opener argument
- Test link resolution at the edges resolve_strict changed
- Find links with markdown-link's scanner; calls stay a layer on top

### Changed

- The compile pass finds `[[links]]` and `![[embeds]]` with `markdown-link`'s scanner, the one the other osdlc tools use. `/[[calls]]`, `\/[[x]]` escapes and hand-written calls stay this crate's, read on top of it. What changes is at the edges: a wikilink holding a `[` or `]`, or code, is no longer a link and is left as written; `[[]]` and `[[ |alias]]` are no longer links to the note itself; a `\|` escaping the pipe in a table cell is no longer part of the target; and a block fragment `#^ id` is read as `#^id`.
- The skills source walk (discovery and `load`) leaves out `.obsidian` and `node_modules` wherever they sit, as it already left out `.trash`: a declared note under one is no longer refused as a stray, and a bundle no longer lists their files. `model::read_notes` also returns the vault's link index, built from the same walk when the skills root is the vault, else from one walk of the vault, and `CompileSource::links` lets compile use it instead of walking the vault once per component. `compile::vault_walk_options` is the walk compile indexes a vault with. `compile::vault_walk_errors` lists what that walk cannot read, for a caller that skips it.
- A `[[` that is not a link is refused as `unresolved-syntax`, like any other Obsidian syntax left in a compiled file: a `[` or `]` before the closing `]]`, a target that is only code or has code in it, an empty target (`[[]]`, `[[ |alias]]`), or no closing `]]`. Such notes used to compile with the brackets left as written. A Markdown link beside a `[`, such as `[[WIP] Fix](url)`, is not refused. Code, HTML comments and a resource's frontmatter are not checked.
- vfs-seam 0.2, vfs-walk 0.2, markdown-vault-fs 0.5, markdown-link 0.8, markdown-corpus 0.2 and markdown-relink 0.3. File times are nanoseconds.

## [0.42.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.41.0...tradecraft-core/v0.42.0) - 2026-11-05

### Other

- Rename markdown-vault to markdown-corpus; bump osdlc#618 pin
- Plain walks through vfs-walk; bump osdlc#618 pin
- resolve at load; the pass count is a detail
- link resolution at the edges follows markdown-link
- Resolve links, select fragments and write hrefs with the shared crates
- Honour the vault's excluded files
- Walk the vault with markdown-vault-fs
- Vfs from vfs-seam; bump the osdlc crates to osdlc/osdlc#618
- Expose the marketplace model: loadMarketplace in wasm, list --model in the CLI
- Publish renders through the model and translators; cursor and pi take packs
- Marketplace model and harness translators; build renders through them
- Harness profile: one row of facts per harness
- Fix the review findings on the comment sweep
- make doc comments match the code

### Added

- `harness`: one `HarnessProfile` row per harness, and a `HarnessTranslator` per harness that writes the marketplace model as a `FileTree`.
- `model`: the marketplace model and its two-pass `load` — every note read, then every link and call resolved — which `build` and `check` now render from.

### Changed

- `build` and `check` apply a note's `sw-overrides` block for each harness to that harness's tree, as `publish` does. A block naming an unknown target, or a key its harness does not read, now refuses the build (`unknown-target`, `unknown-override-key`).
- `publish` of a plugin note to `cursor` or `pi` writes that harness's pack — its manifest and its members' skills, in the shape `build` writes — instead of refusing `no-renderer`. Every publish renders through the same model and translator as `build`.
- Discovery leaves out the files the vault excludes in Obsidian ("Excluded files", `userIgnoreFilters` in `.obsidian/app.json`), so `build`, `check` and a whole-vault `publish` no longer publish them. Links may still point at them.
- Links resolve through `markdown-link`'s `LinkIndex::resolve_strict`, so they resolve as other osdlc tools resolve them. An exact path, a path from the linking note's folder and a unique name resolve as before, and an ambiguous name is still refused (`link-ambiguous`), its candidates now listed shortest path first. What changes is at the edges: a partial path (`[[sub/x]]`) names the one file whose path ends with it, where it used to fall back to the bare name and be refused when that name was shared; a `./` target is relative to the linking note (a `../` one is still refused, `unsafe-path`); a percent-encoded target is decoded.
- Asset, script, bundle and adoption-source walks go through the new `vfs-walk` crate, with no vault rules; the vault walks go through `markdown-vault-fs`. The files each walk finds are unchanged.
- `vfs` re-exports the `vfs-seam` crate, the file-access trait the osdlc vault crates share. The paths are unchanged. A `Vfs` method now returns `VfsError`, which `?` turns into `CoreError::Io` with the same message, and `Vfs` has a required `metadata` method (size, modification time, directory, symlink).

## [0.41.0](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.40.2...tradecraft-core/v0.41.0) - 2026-10-30

### Fixed

- machine-file path resolution, refusal and help wording; drop old project name from changelogs

### Removed

- handling of old names; fix config and doc errors

## [0.40.2](https://github.com/osdlc/skillwright/compare/tradecraft-core/v0.40.1...tradecraft-core/v0.40.2) - 2026-10-30

### Other

- tradecraft-core now lives in https://github.com/osdlc/skillwright. Repository and documentation links point there.

## [0.40.1](https://github.com/osdlc/osdlc/compare/tradecraft-core/v0.40.0...tradecraft-core/v0.40.1) - 2026-10-29

### Other

- updated the following local packages: agent-adapt, markdown-link

## [0.40.0] - 2026-10-28

### Changed

- The CLI is now `skillwright`, and the names this library writes follow it. The default frontmatter namespace is `sw` (`sw-kind`, `sw-targets`, …), the manifest is `.skillwright/manifest.json`, a build stages in `.skillwright-stage`, generated files carry `Generated by skillwright`, and the project file is `skillwright.yaml`.
- Under the default namespace, a note with a `tc-*` key or a `tc:` block is refused (`old-key`), naming the key and its `sw-*` spelling, or saying to set `namespace: tc`.

### Migration

- A host that relied on `Namespace::default()` reading `tc-*` keys keeps that behaviour with `Namespace::new("tc")`.
- A destination with `.tradecraft/manifest.json` and no current manifest is refused with a rename hint, as the earlier folder already was. `Unusable::OldFolder` now carries the old folder's name.
- A marketplace tree built with the `Generated by tradecraft` marker is still recognised as this library's own, so a build replaces it.

## [0.39.2](https://github.com/osdlc/osdlc/compare/tradecraft-core/v0.39.1...tradecraft-core/v0.39.2) - 2026-10-28

### Other

- updated the following local packages: yaml-splice, markdown-link

## [0.39.1] - Unreleased

First public release. A file-canonical model of a vault of markdown skill notes: scan it, validate
each note against the Agent Skills specification, and publish or build it into each coding-agent
tool's own on-disk format, through a filesystem seam that also runs under WebAssembly. The crate is
`tradecraft-core`, imported as `tradecraft_core`.

### Names

- `Namespace::default()` is `tc`, so the claimed and stripped frontmatter keys are `tc-*`.
- `MANIFEST_RELATIVE_PATH` is `.tradecraft/manifest.json`. A build stages in `.tradecraft-stage`,
  and generated files carry the `Generated by tradecraft` marker.
- `PROJECT_FILE` is `tradecraft.yaml`.

### Errors for files from before the rename

- `Unusable::OldFolder`: the destination has the earlier folder's `manifest.json` and no
  `.tradecraft/manifest.json`. The old manifest is not read. A publish refuses with one
  `bad-manifest` row that says to rename the folder to `.tradecraft/`, and `status` reports
  `unknown` with the same reason.
- A marketplace tree built under the earlier project's generated-file marker is refused with
  `old-tree`, which says to delete the tree and rebuild.

### Added

- `authoring::draft_refusal_for`. A hook note that cannot be rendered is refused when it is written.

### Dependencies

- The dependencies are the published crates: `agent-adapt` 0.19, `markdown-link` 0.5,
  `path-guard` 0.3, `yaml-splice` 0.3 and `frontmatter-lossless` 1.1. `yaml-splice`'s `Value`
  appears in `authoring::FieldEdit`.
- `assert_destination_allowed` and the other destination checks refuse an empty or relative path
  with `refused: unsafe-path`. `path-guard` 0.3 compares absolute paths only.
- The crate turns on `serde_json`'s `preserve_order` feature. A parsed hooks file or manifest keeps
  its source order, so reports list entries as the author wrote them.

### Known limitations

- Windows is not supported yet. The crate builds there, but its tests are not run on Windows.
