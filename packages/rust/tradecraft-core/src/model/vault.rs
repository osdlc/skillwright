//! Loading a vault: check its layout, read its root file, and list its
//! marketplaces with each one's note. [`load_vault`] does it in one call.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::layout::{DIST_DIR, Layout, MARKETPLACES_DIR, Place, read_layout};
use crate::refusal;
use crate::settings::{ROOT_FILE, RootFile, parse_root_file};
use crate::text::named;
use crate::vfs::Vfs;

/// Which part of the vault a run covers. On the wire it is the two optional
/// keys of [`ScopeKeys`]: with neither, it is [`BuildScope::Vault`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "ScopeKeys", into = "ScopeKeys")]
pub enum BuildScope {
    /// Every marketplace.
    #[default]
    Vault,
    /// The marketplace of this folder.
    Marketplace(String),
    /// One plugin. Its whole marketplace is loaded and checked, and only what
    /// the plugin owns in the output is compared and written.
    Plugin {
        /// The marketplace holding it. `None` takes the only one that holds a
        /// plugin of this name.
        marketplace: Option<String>,
        /// The plugin's folder.
        plugin: String,
    },
}

/// [`BuildScope`] as a request spells it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScopeKeys {
    /// Which marketplace to build, by folder. Absent builds every one, or
    /// with `plugin`, the one that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    marketplace: Option<String>,
    /// Which plugin to build, by folder. The build writes only its packs and
    /// its entry in each marketplace manifest. `marketplace` is needed when
    /// several marketplaces hold a plugin of this name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    plugin: Option<String>,
}

impl BuildScope {
    /// The scope that `marketplace` and `plugin` name, each when given.
    pub fn new(marketplace: Option<String>, plugin: Option<String>) -> Self {
        match (marketplace, plugin) {
            (marketplace, Some(plugin)) => Self::Plugin {
                marketplace,
                plugin,
            },
            (Some(marketplace), None) => Self::Marketplace(marketplace),
            (None, None) => Self::Vault,
        }
    }

    /// The marketplace this scope names, `None` when it names none.
    pub fn marketplace(&self) -> Option<&str> {
        match self {
            Self::Vault => None,
            Self::Marketplace(name) => Some(name),
            Self::Plugin { marketplace, .. } => marketplace.as_deref(),
        }
    }

    /// The plugin this scope names, `None` when it covers every plugin.
    pub fn plugin(&self) -> Option<&str> {
        match self {
            Self::Vault | Self::Marketplace(_) => None,
            Self::Plugin { plugin, .. } => Some(plugin),
        }
    }
}

impl From<ScopeKeys> for BuildScope {
    fn from(keys: ScopeKeys) -> Self {
        Self::new(keys.marketplace, keys.plugin)
    }
}

impl From<BuildScope> for ScopeKeys {
    fn from(scope: BuildScope) -> Self {
        Self {
            marketplace: scope.marketplace().map(str::to_owned),
            plugin: scope.plugin().map(str::to_owned),
        }
    }
}

/// One marketplace of a loaded vault.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct VaultMarketplace {
    /// The marketplace's folder name, which is its name.
    pub name: String,
    /// `<root>/marketplaces/<m>/`.
    pub dir: PathBuf,
    /// `<root>/marketplaces/<m>/<m>.md`.
    pub note: PathBuf,
    /// Where a build writes it: `<root>/dist/<m>/`.
    pub dist: PathBuf,
}

/// A vault as a build needs it: its root file and its marketplaces.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct LoadedVault {
    /// The vault root.
    pub root: PathBuf,
    /// `<root>/skillwright.md`.
    pub root_file: PathBuf,
    /// The root file, parsed.
    pub settings: RootFile,
    /// The marketplaces the load was asked for, by folder name: every one, or
    /// the one named, or the one holding [`Self::plugin`].
    pub marketplaces: Vec<VaultMarketplace>,
    /// The one plugin the load was asked for. `None` covers every plugin of
    /// [`Self::marketplaces`].
    pub plugin: Option<String>,
    /// The vault's layout, read once.
    pub layout: Layout,
}

impl LoadedVault {
    /// The marketplace named `name`, if the load listed it.
    pub fn marketplace(&self, name: &str) -> Option<&VaultMarketplace> {
        self.marketplaces.iter().find(|m| m.name == name)
    }
}

/// Where a build writes the marketplace `name` of the vault at `root`:
/// `<root>/dist/<name>/` (spec section 9 rule 1).
pub fn dist_dir(root: &Path, name: &str) -> PathBuf {
    root.join(DIST_DIR).join(name)
}

/// Load the vault at `root`: check its layout, read its root file, and list
/// the marketplaces `scope` covers. A build reads each marketplace's note.
/// Find `root` first with [`crate::layout::find_vault_root`], or check a
/// given one with [`crate::layout::check_vault_root`].
///
/// # Errors
///
/// * `refused: layout` — `root` is not a vault root, or the vault breaks the
///   layout (spec section 11).
/// * `refused: malformed-root-file` — the root file cannot be read or parsed.
/// * `refused: unknown-marketplace` — `scope` names no marketplace.
/// * `refused: unknown-plugin` — no marketplace `scope` covers holds the
///   plugin it names.
/// * `refused: ambiguous-plugin` — several hold it, and `scope` names none.
pub fn load_vault(
    vfs: &dyn Vfs,
    root: &Path,
    scope: &BuildScope,
) -> Result<LoadedVault, CoreError> {
    let root = &crate::vfs::normalize(root);
    let layout = read_layout(vfs, root)?;
    let root_file = root.join(ROOT_FILE);
    let settings = read_root_file(vfs, root)?;
    let marketplaces = covered(&layout, scope)?
        .into_iter()
        .map(|name| {
            let dir = root.join(MARKETPLACES_DIR).join(&name);
            VaultMarketplace {
                note: dir.join(format!("{name}.md")),
                dist: dist_dir(root, &name),
                dir,
                name,
            }
        })
        .collect();
    Ok(LoadedVault {
        root: root.to_path_buf(),
        root_file,
        settings,
        marketplaces,
        plugin: scope.plugin().map(str::to_owned),
        layout,
    })
}

/// The marketplaces of `layout` that `scope` covers, by folder name.
///
/// # Errors
///
/// `refused: unknown-marketplace`, `unknown-plugin` and `ambiguous-plugin`,
/// as [`load_vault`] lists them.
fn covered(layout: &Layout, scope: &BuildScope) -> Result<Vec<String>, CoreError> {
    let held = |names: &BTreeSet<&str>| {
        if names.is_empty() {
            "none".to_owned()
        } else {
            let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
            names.join(", ")
        }
    };
    let root = layout.root.display();
    let mut markets: BTreeSet<&str> = layout.marketplaces.iter().map(String::as_str).collect();
    if let Some(name) = scope.marketplace() {
        if !markets.contains(name) {
            return Err(CoreError::refused(
                refusal::UNKNOWN_MARKETPLACE,
                format!(
                    "no marketplace `{name}` in {root}: it holds {}",
                    held(&markets)
                ),
            ));
        }
        markets.retain(|market| *market == name);
    }
    if let Some(name) = scope.plugin() {
        let plugins: BTreeSet<(&str, &str)> = layout
            .files
            .iter()
            .filter(|file| file.place == Place::PluginNote)
            .filter(|file| markets.contains(file.marketplace.as_str()))
            .filter_map(|file| Some((file.marketplace.as_str(), file.plugin.as_deref()?)))
            .collect();
        markets.retain(|market| plugins.contains(&(*market, name)));
        if markets.is_empty() {
            let place = scope
                .marketplace()
                .map(|market| format!("marketplace `{market}` of "))
                .unwrap_or_default();
            return Err(CoreError::refused(
                refusal::UNKNOWN_PLUGIN,
                format!(
                    "no plugin `{name}` in {place}{root}: it holds {}",
                    held(&plugins.iter().map(|(_, plugin)| *plugin).collect())
                ),
            ));
        }
        if markets.len() > 1 {
            return Err(CoreError::refused(
                refusal::AMBIGUOUS_PLUGIN,
                format!(
                    "plugin `{name}` is in more than one marketplace of {root}: {}. Name one \
                     with `marketplace` too",
                    named(&markets)
                ),
            ));
        }
    }
    Ok(markets.into_iter().map(str::to_owned).collect())
}

/// Read and parse the root file of the vault at `root`.
///
/// # Errors
///
/// The read's I/O error, or `refused: malformed-root-file` — the file is
/// not UTF-8 or cannot be parsed.
pub fn read_root_file(vfs: &dyn Vfs, root: &Path) -> Result<RootFile, CoreError> {
    let file = root.join(ROOT_FILE);
    let text = String::from_utf8(vfs.read_file(&file)?)
        .map_err(|_| malformed_root(&file, "it is not UTF-8"))?;
    parse_root_file(&text).map_err(|err| malformed_root(&file, &err.to_string()))
}

/// The refusal for a root file at `file` that cannot be read.
fn malformed_root(file: &Path, detail: &str) -> CoreError {
    CoreError::refused_at(
        refusal::MALFORMED_ROOT_FILE,
        file,
        format!("{detail}. Nothing was written"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vfs::MemVfs;

    fn vault() -> MemVfs {
        let vfs = MemVfs::new();
        for (path, text) in [
            ("/v/skillwright.md", "---\nlicense: MIT\n---\n"),
            (
                "/v/marketplaces/house/house.md",
                "---\ndescription: The house.\n---\n",
            ),
            ("/v/marketplaces/shop/shop.md", "---\n---\n"),
        ] {
            let path = Path::new(path);
            vfs.create_dir_all(path.parent().unwrap()).unwrap();
            vfs.write_file(path, text.as_bytes()).unwrap();
        }
        vfs
    }

    #[test]
    fn a_vault_lists_each_marketplace_with_its_note_and_output() {
        let vfs = vault();
        let loaded = load_vault(&vfs, Path::new("/v"), &BuildScope::Vault).unwrap();
        let names: Vec<&str> = loaded
            .marketplaces
            .iter()
            .map(|m| m.name.as_str())
            .collect();
        assert_eq!(names, ["house", "shop"]);
        let house = loaded.marketplace("house").unwrap();
        assert_eq!(house.note, Path::new("/v/marketplaces/house/house.md"));
        assert_eq!(house.dist, Path::new("/v/dist/house"));
    }

    #[test]
    fn a_root_with_dot_dot_loads_normalized() {
        let vfs = vault();
        let loaded = load_vault(&vfs, Path::new("/v/marketplaces/.."), &BuildScope::Vault).unwrap();
        assert_eq!(loaded.root, Path::new("/v"));
        assert_eq!(
            loaded.marketplace("shop").unwrap().dist,
            Path::new("/v/dist/shop")
        );
    }

    #[test]
    fn one_marketplace_can_be_picked_and_an_unknown_one_is_refused() {
        let vfs = vault();
        let loaded = load_vault(
            &vfs,
            Path::new("/v"),
            &BuildScope::Marketplace("shop".into()),
        )
        .unwrap();
        assert_eq!(loaded.marketplaces.len(), 1);
        assert_eq!(loaded.marketplaces[0].name, "shop");
        let err = load_vault(
            &vfs,
            Path::new("/v"),
            &BuildScope::Marketplace("mall".into()),
        )
        .unwrap_err();
        let said = err.to_string();
        assert!(said.contains("unknown-marketplace"), "{said}");
        assert!(said.contains("`house`, `shop`"), "{said}");
    }
}
