//! The model as one serializable document: what `skillwright model` prints
//! and the wasm `loadModel` returns (D-COMG).
//!
//! The model itself holds the translators' working state. This is the view of
//! it that other tools read, to present a marketplace without parsing notes.
//! `docs/reference/model-json.md` describes it for them. Both hosts call
//! [`marketplace_model`], so they cannot give different documents.
//!
//! # Two kinds of path
//!
//! `source` is a file in the vault, relative to its root. `path` is a file in
//! a built pack laid out as Claude Code's, relative to the pack's root. A
//! link's `path` is the `path` of the component or file it reaches, in the
//! same plugin.
//!
//! # Changing it
//!
//! Raise [`MODEL_SCHEMA_VERSION`] for a change that can break a reader: a
//! field removed or renamed, a field whose type or meaning changes, or a new
//! [`SegmentModel`] type or [`LinkForm`]. A new field or harness does not
//! raise it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use serde_json::{Map, Value};

use super::load::{LoadRequest, built_harnesses, load_for};
use super::vault::{BuildScope, LoadedVault, load_vault};
use super::{
    Body, Component, LinkForm, Marketplace, Plugin, Resolved, Resource, ResourceContent, Segment,
    SkillId,
};
use crate::discover::{DiscoveryWarning, discover_in};
use crate::error::CoreError;
use crate::frontmatter::EntityKind;
use crate::harness::manifest::{
    marketplace_owner, plugin_author, plugin_block, plugin_description, plugin_identity,
    plugin_keywords, plugin_license, plugin_version,
};
use crate::harness::{Harness, Translator};
use crate::layout::{MARKETPLACES_DIR, PLUGINS_DIR};
use crate::vfs::Vfs;

/// The `schema_version` of a [`MarketplaceModel`].
pub const MODEL_SCHEMA_VERSION: u32 = 1;

/// One marketplace of a vault, loaded and resolved.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MarketplaceModel {
    /// The version of this format. It rises when a change can break a reader,
    /// and not when a field is added.
    pub schema_version: u32,
    /// The name the marketplace publishes under.
    pub name: String,
    /// Its note's `description`.
    pub description: Option<String>,
    /// Its note's `version`.
    pub version: Option<String>,
    /// Who publishes it: an object with a `name`, and an `email` and a `url`
    /// when stated. Its `name` is the marketplace's when the note names no
    /// owner.
    pub owner: Value,
    /// The harnesses this document was made for, in report order.
    pub harnesses: Vec<Harness>,
    /// Every plugin, in name order.
    pub plugins: Vec<PluginModel>,
    /// Components no pack has a place for, such as agents, in path order.
    /// They are never resolved.
    pub uncarried: Vec<ComponentModel>,
    /// What the load noticed, in path order.
    pub warnings: Vec<DiscoveryWarning>,
}

/// One plugin. Its manifest fields are the ones a build writes, with the
/// marketplace's and the root file's where the plugin inherits them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PluginModel {
    /// The plugin's name.
    pub name: String,
    /// Its `display_name`.
    pub display_name: Option<String>,
    /// Its `version`, `0.1.0` when its note states none.
    pub version: String,
    /// Its `description`, a list of its skills when its note states none.
    pub description: String,
    /// Its license, `UNLICENSED` when nothing states one.
    pub license: String,
    /// The source repository's URL.
    pub repository: Option<String>,
    /// The documentation's URL.
    pub homepage: Option<String>,
    /// Its author: an object with a `name`, and an `email` and a `url` when
    /// stated.
    pub author: Option<Value>,
    /// Its `category`.
    pub category: Option<String>,
    /// Its `keywords`.
    pub keywords: Vec<String>,
    /// Its harness blocks, by harness, with what it inherits. A key here
    /// replaces the field of that name in that harness's manifest.
    pub blocks: BTreeMap<String, Map<String, Value>>,
    /// Its note, vault-relative.
    pub source: String,
    /// The harnesses, of the document's, whose build carries it.
    pub harnesses: Vec<Harness>,
    /// Its skills, in name order.
    pub skills: Vec<ComponentModel>,
    /// Its commands, in name order.
    pub commands: Vec<ComponentModel>,
    /// The files at its pack's root that belong to no one component: its
    /// compiled `references/`, then what is copied as is.
    pub files: Vec<FileModel>,
    /// The files of the marketplace's `shared/` it uses, in path order.
    pub shared: Vec<SharedFileModel>,
}

/// A skill, a command or an agent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComponentModel {
    /// What it is.
    pub kind: EntityKind,
    /// Its source name, never prefixed.
    pub name: String,
    /// Its `description`.
    pub description: String,
    /// Its note, vault-relative.
    pub source: String,
    /// What the load resolved. `null` when it did not: no harness of the
    /// document's carries this kind of component.
    pub resolved: Option<ResolvedModel>,
}

/// What a load resolves of a component.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolvedModel {
    /// Where its text lands in the pack: `skills/<name>/SKILL.md` or
    /// `commands/<name>.md`.
    pub path: String,
    /// How each harness writes a call to it, such as `/craft:pr-review`.
    /// Only the harnesses of the document's that carry it are keys.
    pub invocations: BTreeMap<String, String>,
    /// Whether a user can call it.
    pub user_invocable: bool,
    /// Whether the model is barred from calling it on its own.
    pub disable_model_invocation: bool,
    /// The hint shown for its arguments, written or derived.
    pub argument_hint: Option<String>,
    /// The arguments it takes, in order.
    pub arguments: Vec<ArgumentModel>,
    /// The tools it may use without asking.
    pub allowed_tools: Vec<String>,
    /// Its harness blocks, by harness, with what it inherits.
    pub blocks: BTreeMap<String, Map<String, Value>>,
    /// Its body, without frontmatter.
    pub body: Vec<SegmentModel>,
    /// The files in its folder, in path order.
    pub files: Vec<FileModel>,
}

/// One argument of a skill or a command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArgumentModel {
    /// Its name.
    pub name: String,
    /// What it is for.
    pub description: Option<String>,
    /// Whether the caller must give it.
    pub required: bool,
    /// The values it accepts. `null` means any.
    pub values: Option<Vec<String>>,
    /// The value used when the caller gives none.
    pub default: Option<String>,
}

/// A file a pack ships.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileModel {
    /// Where it lands in the pack.
    pub path: String,
    /// Whether it is executable.
    pub executable: bool,
    /// Its text, frontmatter included, when it is Markdown a build compiles.
    /// `null` for a file copied as is.
    pub body: Option<Vec<SegmentModel>>,
}

/// A file of the marketplace's `shared/` that a plugin uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharedFileModel {
    /// The file, vault-relative.
    pub source: String,
    /// The harnesses, of the document's, whose pack ships it.
    pub harnesses: Vec<Harness>,
    /// The file as it ships.
    #[serde(flatten)]
    pub file: FileModel,
}

/// One piece of a body. The pieces in order are the whole text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SegmentModel {
    /// Markdown.
    Text {
        /// The text.
        text: String,
    },
    /// A link to a file in the same plugin.
    Link {
        /// The linked component's or file's `path`.
        path: String,
        /// The linked file, vault-relative.
        source: String,
        /// The link text, as escaped Markdown. Empty for an `href`.
        label: String,
        /// What follows the path in the link, such as `#a-heading`. Empty for
        /// none.
        suffix: String,
        /// How the link is written.
        form: LinkForm,
    },
    /// A call to a skill or a command. The text around it holds the backticks
    /// it is written in.
    Call {
        /// What it calls. That component's `invocations` say how each harness
        /// writes it.
        target: SkillId,
    },
    /// An embedded file as a fenced block. Nothing in it is a link or a call.
    Literal {
        /// The block, fences included.
        text: String,
    },
    /// The location of a file in the installed plugin, which each harness
    /// writes its own way.
    PluginRoot {
        /// The `path` of the file it names.
        path: String,
    },
}

/// [`marketplace_model`] for a host with a request and no loaded vault.
///
/// # Errors
///
/// What [`load_vault`] and [`marketplace_model`] refuse.
pub fn load_marketplace_model(
    vfs: &dyn Vfs,
    request: &LoadRequest,
) -> Result<MarketplaceModel, CoreError> {
    let scope = BuildScope::new(request.marketplace.clone(), None);
    let loaded = load_vault(vfs, &request.vault_root, &scope)?;
    marketplace_model(vfs, &loaded, &request.harnesses)
}

/// The document for the one marketplace `loaded` covers. `harnesses` replaces
/// the root file's `build.harnesses`; empty means that list.
///
/// The marketplace is rendered for each harness and the result dropped, so
/// what a build refuses in the vault is refused here. The output folder is
/// not read.
///
/// # Errors
///
/// * `refused: ambiguous-marketplace` when `loaded` covers several.
/// * Everything a build refuses before it reads `dist/<m>/`.
pub fn marketplace_model(
    vfs: &dyn Vfs,
    loaded: &LoadedVault,
    harnesses: &BTreeSet<String>,
) -> Result<MarketplaceModel, CoreError> {
    let harnesses = built_harnesses(&loaded.settings, harnesses)?;
    let scan = discover_in(vfs, &loaded.layout)?;
    let name = match loaded.marketplaces.as_slice() {
        [only] => Some(only.name.as_str()),
        // The load refuses, naming them.
        _ => None,
    };
    let defaults = &loaded.settings.defaults;
    let market = load_for(vfs, &loaded.layout, &scan, name, &harnesses, defaults)?;
    for &harness in &harnesses {
        Translator(harness).translate(&market)?;
    }
    MarketplaceModel::of(&market, harnesses)
}

impl MarketplaceModel {
    fn of(market: &Marketplace, harnesses: Vec<Harness>) -> Result<Self, CoreError> {
        Ok(Self {
            schema_version: MODEL_SCHEMA_VERSION,
            name: market.name.clone(),
            description: market.config.description.clone(),
            version: market.config.identity.version.clone(),
            owner: marketplace_owner(&market.config, &market.name),
            plugins: market
                .plugins
                .values()
                .map(|plugin| PluginModel::of(market, plugin, &harnesses))
                .collect::<Result<_, _>>()?,
            uncarried: market
                .uncarried
                .iter()
                .map(|component| ComponentModel::of(component, None))
                .collect(),
            warnings: market.warnings.clone(),
            harnesses,
        })
    }
}

impl PluginModel {
    fn of(market: &Marketplace, plugin: &Plugin, harnesses: &[Harness]) -> Result<Self, CoreError> {
        let (config, name) = (&market.config, plugin.name.as_str());
        let identity = plugin_identity(config, name);
        let skills: Vec<&str> = plugin.skills.iter().map(Component::name).collect();
        let components = |list: &[Component]| {
            list.iter()
                .map(|component| {
                    let resolved = component
                        .resolved
                        .as_ref()
                        .map(|resolved| ResolvedModel::of(plugin, component, resolved, harnesses))
                        .transpose()?;
                    Ok(ComponentModel::of(component, resolved))
                })
                .collect::<Result<Vec<_>, CoreError>>()
        };
        let references = plugin.references.iter().map(|file| FileModel::of("", file));
        let assets = plugin.assets.iter().map(|asset| FileModel {
            path: asset.dest.clone(),
            executable: asset.executable,
            body: None,
        });
        Ok(Self {
            name: name.to_owned(),
            display_name: identity.display_name,
            version: plugin_version(config, name),
            description: plugin_description(config, name, &skills),
            license: plugin_license(config, name),
            repository: identity.repository,
            homepage: identity.homepage,
            author: plugin_author(config, name),
            category: identity.category,
            keywords: plugin_keywords(config, name),
            blocks: Harness::ALL
                .into_iter()
                .map(|harness| (harness.to_string(), plugin_block(config, name, harness)))
                .filter(|(_, block)| !block.is_empty())
                .collect(),
            source: format!(
                "{MARKETPLACES_DIR}/{}/{PLUGINS_DIR}/{name}/{name}.md",
                market.name
            ),
            harnesses: harnesses
                .iter()
                .copied()
                .filter(|&harness| plugin.carried_by(|c| Translator(harness).admits(c)))
                .collect(),
            skills: components(&plugin.skills)?,
            commands: components(&plugin.commands)?,
            files: references.chain(assets).collect(),
            shared: plugin
                .shared
                .iter()
                .map(|shared| SharedFileModel {
                    source: shared.source.clone(),
                    harnesses: shared.harnesses.iter().copied().collect(),
                    file: FileModel::of("", &shared.file),
                })
                .collect(),
        })
    }
}

impl ComponentModel {
    fn of(component: &Component, resolved: Option<ResolvedModel>) -> Self {
        Self {
            kind: component.kind(),
            name: component.name().to_owned(),
            description: component.discovered.description.clone(),
            source: component.path().to_owned(),
            resolved,
        }
    }
}

impl ResolvedModel {
    fn of(
        plugin: &Plugin,
        component: &Component,
        resolved: &Resolved,
        harnesses: &[Harness],
    ) -> Result<Self, CoreError> {
        let content = &resolved.content;
        let name = component.name();
        let (path, folder) = match component.kind() {
            EntityKind::Command => (format!("commands/{name}.md"), "commands/".to_owned()),
            _ => (format!("skills/{name}/SKILL.md"), format!("skills/{name}/")),
        };
        let mut invocations = BTreeMap::new();
        for &harness in harnesses {
            if Translator(harness).admits(component) {
                let call = Translator(harness).invocation(plugin, name)?;
                invocations.insert(harness.to_string(), call);
            }
        }
        Ok(Self {
            path,
            invocations,
            user_invocable: content.user_invocable,
            disable_model_invocation: content.disable_model_invocation,
            argument_hint: content.argument_hint.clone(),
            arguments: content
                .arguments
                .iter()
                .map(|argument| ArgumentModel {
                    name: argument.name.clone(),
                    description: argument.description.clone(),
                    required: argument.required,
                    values: argument.values.clone(),
                    default: argument.default.clone(),
                })
                .collect(),
            allowed_tools: content.allowed_tools.clone(),
            blocks: component.extensions.blocks.clone(),
            body: body(&resolved.body),
            files: resolved
                .resources
                .iter()
                .map(|file| FileModel::of(&folder, file))
                .collect(),
        })
    }
}

impl FileModel {
    /// `file`, whose path is relative to `folder` of the pack.
    fn of(folder: &str, file: &Resource) -> Self {
        Self {
            path: crate::vfs::forward_slashed(Path::new(&format!("{folder}{}", file.path))),
            executable: file.executable,
            body: match &file.content {
                ResourceContent::Body { body: text } => Some(body(text)),
                ResourceContent::Bytes { .. } => None,
            },
        }
    }
}

fn body(body: &Body) -> Vec<SegmentModel> {
    body.segments
        .iter()
        .map(|segment| match segment {
            Segment::Text { text } => SegmentModel::Text { text: text.clone() },
            Segment::Link { target } => SegmentModel::Link {
                path: target.to.clone(),
                source: target.path.clone(),
                label: target.label.clone(),
                suffix: target.suffix.clone(),
                form: target.form,
            },
            Segment::Call { call } => SegmentModel::Call {
                target: call.skill.clone(),
            },
            Segment::Literal { text } => SegmentModel::Literal { text: text.clone() },
            Segment::PluginRoot { path } => SegmentModel::PluginRoot {
                path: path.path.clone(),
            },
        })
        .collect()
}
