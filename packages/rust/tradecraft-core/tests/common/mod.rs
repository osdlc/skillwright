//! What more than one integration test here needs. A vault is at `/v`.

// Each test binary compiles this module and uses part of it.
#![allow(dead_code)]

use std::path::Path;

use serde_json::Value;
use tradecraft_core::{
    BuildScope, CoreError, DiscoveryWarning, ExportReport, MemVfs, VaultRequest, Vfs, load_vault,
};

/// `build_vault` over the one marketplace a request covers: its report.
pub fn export(vfs: &dyn Vfs, request: &VaultRequest) -> Result<ExportReport, CoreError> {
    let mut report = tradecraft_core::build_vault(vfs, request)?;
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    Ok(report.marketplaces.remove(0).report)
}

/// Builds the first marketplace for `harnesses`, or for what the root file
/// names when empty, and returns the warnings.
pub fn build_for(vfs: &dyn Vfs, harnesses: &[&str]) -> Result<Vec<DiscoveryWarning>, CoreError> {
    let loaded = load_vault(vfs, Path::new("/v"), &BuildScope::Vault)?;
    let mut request = VaultRequest::for_marketplace(&loaded.root, &loaded.marketplaces[0].name);
    request.options.harnesses = harnesses.iter().map(|h| (*h).to_owned()).collect();
    export(vfs, &request).map(|report| report.warnings)
}

/// The error of [`build_for`], as text.
pub fn refusal_for(vfs: &dyn Vfs, harnesses: &[&str]) -> String {
    match build_for(vfs, harnesses) {
        Ok(_) => panic!("the build succeeded"),
        Err(err) => err.to_string(),
    }
}

/// Writes `text` to the vault's `rel`, creating its folder.
pub fn put(vfs: &MemVfs, rel: &str, text: &str) {
    let path = Path::new("/v").join(rel);
    vfs.create_dir_all(path.parent().unwrap()).unwrap();
    vfs.write_file(&path, text.as_bytes()).unwrap();
}

/// The text of the vault's `rel`.
pub fn read(vfs: &dyn Vfs, rel: &str) -> String {
    text_at(vfs, &format!("/v/{rel}"))
}

/// Whether the vault holds `rel`.
pub fn exists(vfs: &dyn Vfs, rel: &str) -> bool {
    vfs.exists(&Path::new("/v").join(rel))
}

/// The text at an absolute path.
pub fn text_at(vfs: &dyn Vfs, path: &str) -> String {
    let bytes = vfs
        .read_file(Path::new(path))
        .unwrap_or_else(|err| panic!("{path}: {err}"));
    String::from_utf8(bytes).unwrap_or_else(|_| panic!("{path} is not UTF-8"))
}

/// Every file under `dir`, relative to the vault, sorted. Empty when `dir` is
/// missing.
pub fn files_under(vfs: &dyn Vfs, dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for entry in vfs.read_dir(dir).unwrap_or_default() {
        let path = dir.join(&entry.name);
        if entry.is_dir {
            out.extend(files_under(vfs, &path));
        } else {
            let rel = path.strip_prefix("/v").unwrap_or(&path);
            out.push(rel.to_string_lossy().into_owned());
        }
    }
    out.sort();
    out
}

/// A vault with marketplace `acme` and plugin `tools`, plus `files` under the
/// plugin folder.
pub fn tools_vault(files: &[(&str, &str)]) -> MemVfs {
    let plugin = "marketplaces/acme/plugins/tools";
    let vfs = MemVfs::new();
    put(&vfs, "skillwright.md", "---\n---\n");
    put(&vfs, "marketplaces/acme/acme.md", "---\n---\n");
    put(
        &vfs,
        &format!("{plugin}/tools.md"),
        "---\nversion: 1.0.0\n---\n",
    );
    for (path, text) in files {
        put(&vfs, &format!("{plugin}/{path}"), text);
    }
    vfs
}

/// A skill note with `body`.
pub fn skill(body: &str) -> String {
    format!("---\ndescription: Use it.\n---\n\n{body}\n")
}

/// YAML as JSON, to compare what a build wrote.
pub fn yaml(text: &str) -> Value {
    fn json(value: &yaml_splice::Value) -> Value {
        use yaml_splice::Value as Yaml;
        match value {
            Yaml::Null => Value::Null,
            Yaml::Bool(value) => (*value).into(),
            Yaml::Int(value) => (*value).into(),
            Yaml::Float(value) => (*value).into(),
            Yaml::BigInt(value) => panic!("no test writes {value}"),
            Yaml::Str(value) => value.as_str().into(),
            Yaml::Seq(items) => items.iter().map(json).collect(),
            Yaml::Map(map) => map.iter().map(|(k, v)| (k.to_owned(), json(v))).collect(),
        }
    }
    json(&yaml_splice::parse::parse(text).unwrap())
}
