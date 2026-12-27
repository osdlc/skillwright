//! One plugin's entry in a marketplace manifest, replaced with every other
//! byte of the file kept.

use std::path::Path;

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::error::CoreError;
use crate::refusal;
use crate::vfs::Vfs;

/// A manifest's text, cut at its `plugins` list.
struct Catalog<'a> {
    before: &'a str,
    entries: Vec<&'a str>,
    after: &'a str,
}

impl<'a> Catalog<'a> {
    /// `None` when `text` is not a JSON object with one `plugins` list.
    fn read(text: &'a str) -> Option<Self> {
        #[derive(Deserialize)]
        struct Manifest<'a> {
            #[serde(borrow)]
            plugins: &'a RawValue,
        }
        let list = serde_json::from_str::<Manifest>(text).ok()?.plugins.get();
        let entries: Vec<&RawValue> = serde_json::from_str(list).ok()?;
        // `list` is borrowed from `text`, so the addresses give its place.
        let start = list.as_ptr() as usize - text.as_ptr() as usize;
        Some(Self {
            before: &text[..start],
            entries: entries.into_iter().map(RawValue::get).collect(),
            after: &text[start + list.len()..],
        })
    }

    /// The manifest's text, its list laid out as
    /// [`stable_json`](crate::harness::manifest::stable_json) lays one out.
    fn text(&self) -> String {
        let list = if self.entries.is_empty() {
            "[]".to_owned()
        } else {
            format!("[\n    {}\n  ]", self.entries.join(",\n    "))
        };
        [self.before, &list, self.after].concat()
    }
}

/// The `name` of a manifest entry, empty when it has none.
fn name_of(entry: &str) -> String {
    #[derive(Deserialize)]
    struct Named {
        name: String,
    }
    serde_json::from_str::<Named>(entry).map_or_else(|_| String::new(), |entry| entry.name)
}

/// The manifest at `path` with `plugin`'s entry made the one `rendered`, a
/// render of the whole marketplace's manifest, gives it: replaced where it
/// stands, added in name order, or removed when `rendered` lists none. With
/// no manifest at `path`, it is `rendered` listing only `plugin`, or `None`
/// when `rendered` does not list it.
///
/// With `baseline`, the file is only compared with and never written, so one
/// that cannot be read counts as no manifest.
///
/// # Errors
///
/// `refused: foreign-tree` — what is at `path` is not a JSON object with a
/// `plugins` list, so there is nowhere to put the entry.
pub(super) fn with_entry(
    vfs: &dyn Vfs,
    path: &Path,
    rendered: &[u8],
    plugin: &str,
    baseline: bool,
) -> Result<Option<Vec<u8>>, CoreError> {
    let rendered = String::from_utf8_lossy(rendered);
    let unreadable = || {
        CoreError::refused(
            refusal::FOREIGN_TREE,
            format!(
                "{} is not a marketplace manifest with a `plugins` list, so the entry of plugin \
                 `{plugin}` cannot be replaced in it. Build the whole marketplace, or move the \
                 file aside. Nothing was written",
                path.display()
            ),
        )
    };
    let mut fresh = Catalog::read(&rendered).ok_or_else(unreadable)?;
    fresh.entries.retain(|entry| name_of(entry) == plugin);
    let alone = || (!fresh.entries.is_empty()).then(|| fresh.text().into_bytes());
    if !vfs.exists(path) {
        return Ok(alone());
    }
    let installed = vfs
        .read_file(path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    let mut catalog = match Catalog::read(&installed) {
        Some(catalog) => catalog,
        None if baseline => return Ok(alone()),
        None => return Err(unreadable()),
    };
    let names: Vec<String> = catalog.entries.iter().map(|entry| name_of(entry)).collect();
    let at = names
        .iter()
        .position(|name| name == plugin)
        .or_else(|| names.iter().position(|name| name.as_str() > plugin))
        .unwrap_or(names.len());
    let own = |entry: &&str| name_of(entry) == plugin;
    if catalog
        .entries
        .iter()
        .copied()
        .filter(own)
        .eq(fresh.entries.iter().copied())
    {
        return Ok(Some(installed.into_bytes()));
    }
    catalog.entries.retain(|entry| !own(entry));
    catalog.entries.splice(at..at, fresh.entries);
    Ok(Some(catalog.text().into_bytes()))
}
