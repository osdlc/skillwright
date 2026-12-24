//! The files of a marketplace's `shared/` that one plugin uses, each compiled
//! for that plugin's pack (spec section 3 rule 18).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::load::shared_markdown;
use super::{Plugin, Resource, ResourceContent, SharedFile, segments};
use crate::compile::{CallContext, CompileSource, compile_note};
use crate::discover::DiscoveryWarning;
use crate::error::CoreError;
use crate::harness::Harness;
use crate::hooks_file::{RootKind, carried_hooks, plugin_root_refs};
use crate::layout::{Layout, LayoutFile, Place};
use crate::refusal;
use crate::vfs::Vfs;

/// What compiling a note at one plugin's pack root needs.
pub(super) struct PackNotes<'a> {
    pub(super) vfs: &'a dyn Vfs,
    pub(super) layout: &'a Layout,
    pub(super) market: &'a str,
    pub(super) plugin: &'a str,
    pub(super) calls: &'a CallContext<'a>,
}

impl PackNotes<'_> {
    /// The Markdown file `source`, compiled as it lands at `path` in the
    /// pack, and the marketplace's shared files it uses. Its frontmatter
    /// ships as written. What the compile warned about is appended to
    /// `warnings`.
    ///
    /// # Errors
    ///
    /// What [`compile_note`] refuses.
    pub(super) fn compile(
        &self,
        source: &Path,
        path: &str,
        warnings: &mut Vec<DiscoveryWarning>,
    ) -> Result<(Resource, BTreeSet<PathBuf>), CoreError> {
        let raw = crate::note::read_utf8(self.vfs, source)?;
        let split = frontmatter_lossless::split(&raw);
        let compile = CompileSource {
            layout: self.layout,
            entry_path: source,
            plugin: Some(self.plugin),
            skill_name: path,
            calls: self.calls,
        };
        let compiled = compile_note(self.vfs, &compile, split.body)?;
        warnings.extend(compiled.warnings);
        let text = frontmatter_lossless::compose(split.yaml, &compiled.body, split.shape);
        let resource = Resource {
            path: path.to_owned(),
            content: ResourceContent::Body {
                body: segments(&text, &compiled.recorded),
            },
            executable: self.vfs.is_executable(source),
        };
        Ok((resource, compiled.shared))
    }

    /// The marketplace-shared file at `source` for this pack, and the shared
    /// files it uses in turn. Markdown in `references/` is compiled, and
    /// anything else is copied, as a plugin's own files are.
    fn shared_file(
        &self,
        file: &LayoutFile,
        path: &str,
        warnings: &mut Vec<DiscoveryWarning>,
    ) -> Result<(Resource, BTreeSet<PathBuf>), CoreError> {
        if shared_markdown(&file.place) {
            return self.compile(&file.path, path, warnings);
        }
        let resource = Resource {
            path: path.to_owned(),
            content: ResourceContent::Bytes {
                bytes: self.vfs.read_file(&file.path)?,
            },
            executable: self.vfs.is_executable(&file.path),
        };
        Ok((resource, BTreeSet::new()))
    }
}

/// The marketplace's shared files `plugin` uses, directly or through another
/// one, each compiled once. `by_references` are those its own shared
/// `references/` use. Each carries the harnesses whose pack holds a user of
/// it, so one that only a command uses ships only where commands do, and a
/// build of fewer harnesses writes the same packs.
///
/// # Errors
///
/// * `refused: path-collision` — a used file and the plugin's own land on one
///   path.
/// * What [`compile_note`] refuses.
pub(super) fn marketplace_shared(
    pack: &PackNotes<'_>,
    plugin: &Plugin,
    by_references: BTreeSet<PathBuf>,
    warnings: &mut Vec<DiscoveryWarning>,
) -> Result<Vec<SharedFile>, CoreError> {
    let mut queue: Vec<(PathBuf, BTreeSet<Harness>)> = direct_uses(pack, plugin);
    let all: BTreeSet<Harness> = Harness::ALL.into_iter().collect();
    queue.extend(by_references.into_iter().map(|path| (path, all.clone())));

    let mut out: BTreeMap<PathBuf, (SharedFile, BTreeSet<PathBuf>)> = BTreeMap::new();
    while let Some((source, harnesses)) = queue.pop() {
        if !out.contains_key(&source) {
            let Some(file) = pack.layout.file(&source) else {
                continue;
            };
            let Place::Shared { path, .. } = &file.place else {
                continue;
            };
            refuse_collision(pack, file, path)?;
            let (resource, uses) = pack.shared_file(file, path, warnings)?;
            let shared = SharedFile {
                source: file.rel.clone(),
                file: resource,
                harnesses: BTreeSet::new(),
            };
            out.insert(source.clone(), (shared, uses));
        }
        let Some((shared, uses)) = out.get_mut(&source) else {
            continue;
        };
        // Queued again only when it gains a harness, so a loop of links ends.
        let before = shared.harnesses.len();
        shared.harnesses.extend(harnesses);
        if shared.harnesses.len() > before {
            queue.extend(
                uses.iter()
                    .map(|path| (path.clone(), shared.harnesses.clone())),
            );
        }
    }
    Ok(out.into_values().map(|(shared, _)| shared).collect())
}

/// The shared files the plugin's components and hooks use, each with the
/// harnesses whose pack holds the user.
fn direct_uses(pack: &PackNotes<'_>, plugin: &Plugin) -> Vec<(PathBuf, BTreeSet<Harness>)> {
    let mut out = Vec::new();
    for component in plugin.components() {
        let Some(resolved) = &component.resolved else {
            continue;
        };
        let carriers: BTreeSet<Harness> = Harness::ALL
            .into_iter()
            .filter(|harness| harness.format().carries(component.kind()))
            .collect();
        out.extend(
            resolved
                .shared
                .iter()
                .map(|path| (path.clone(), carriers.clone())),
        );
    }
    let Some(hooks) = &plugin.hooks_file else {
        return out;
    };
    for harness in Harness::ALL {
        if !harness.format().policy.carries_hooks {
            continue;
        }
        for hook in carried_hooks(&hooks.hooks, harness.profile().runtime) {
            let command = hook.command.unwrap_or_default();
            for found in plugin_root_refs(&command) {
                if let RootKind::Path(path) = found.kind
                    && let Some(file) = pack.layout.shared_at(pack.market, Some(pack.plugin), path)
                {
                    out.push((file.path.clone(), BTreeSet::from([harness])));
                }
            }
        }
    }
    out
}

/// Refuses the marketplace-shared `file`, landing at `path`, when a file the
/// plugin ships itself lands there too, or where one needs a folder the other
/// is. Case is ignored, because some file systems ignore it.
///
/// # Errors
///
/// `refused: path-collision`, naming both.
fn refuse_collision(pack: &PackNotes<'_>, file: &LayoutFile, path: &str) -> Result<(), CoreError> {
    let wanted = path.to_lowercase();
    let clash = pack.layout.files_of(pack.market).find(|own| {
        let Place::Shared {
            skill: None, path, ..
        } = &own.place
        else {
            return false;
        };
        let own_path = path.to_lowercase();
        own.plugin.as_deref() == Some(pack.plugin)
            && (own_path == wanted
                || own_path.starts_with(&format!("{wanted}/"))
                || wanted.starts_with(&format!("{own_path}/")))
    });
    match clash {
        None => Ok(()),
        Some(own) => Err(CoreError::refused(
            refusal::PATH_COLLISION,
            format!(
                "plugin `{}` uses `{}` and has its own `{}`, and both would land at `{path}` in \
                 its pack. Rename or remove one (section 3 rule 18)",
                pack.plugin, file.rel, own.rel
            ),
        )),
    }
}
