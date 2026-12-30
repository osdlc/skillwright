//! The root file as the one config channel at the API, and `build_vault`:
//! every marketplace planned, then all written or none.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use tradecraft_core::vfs::{DirEntry, Expect, Metadata, VfsError, WriteIfGuarantee, WriteOutcome};
use tradecraft_core::{
    BuildOptions, BuildScope, CoreError, ExportMode, ExportReport, ExportUnit, MemVfs,
    VaultRequest, Vfs, build_vault, discover::discover_in, load_vault, model::LoadRequest, plan,
    plan_scanned, refusal,
};

const SKILL: &str = "---\ndescription: Use it.\n---\n\nBody.\n";

/// A vault at `/v` whose root file holds `root`, with one marketplace per
/// name in `markets`, each holding plugin `tools` and skill `review`.
fn vault(root: &str, markets: &[&str]) -> MemVfs {
    let vfs = MemVfs::new();
    let mut files = vec![("skillwright.md".to_owned(), format!("---\n{root}---\n"))];
    for m in markets {
        files.push((format!("marketplaces/{m}/{m}.md"), "---\n---\n".to_owned()));
        files.push((
            format!("marketplaces/{m}/plugins/tools/tools.md"),
            "---\n---\n".to_owned(),
        ));
        files.push((
            format!("marketplaces/{m}/plugins/tools/skills/review/review.md"),
            SKILL.to_owned(),
        ));
    }
    for (path, text) in files {
        write(&vfs, &format!("/v/{path}"), &text);
    }
    vfs
}

fn write(vfs: &MemVfs, path: &str, text: &str) {
    let path = Path::new(path);
    vfs.create_dir_all(path.parent().unwrap()).unwrap();
    vfs.write_file(path, text.as_bytes()).unwrap();
}

fn request(marketplace: &str) -> VaultRequest {
    VaultRequest::for_marketplace("/v", marketplace)
}

/// Every file under `dir`, with its bytes.
fn files_under(vfs: &MemVfs, dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    if !vfs.exists(dir) {
        return out;
    }
    for entry in vfs.read_dir(dir).unwrap() {
        let path = dir.join(&entry.name);
        if entry.is_dir {
            out.extend(files_under(vfs, &path));
        } else {
            out.insert(path.clone(), vfs.read_file(&path).unwrap());
        }
    }
    out
}

#[test]
fn every_request_refuses_defaults() {
    let json = r#"{ "vault_root": "/v", "defaults": { "license": "MIT" } }"#;
    for err in [
        serde_json::from_str::<LoadRequest>(json).unwrap_err(),
        serde_json::from_str::<VaultRequest>(json).unwrap_err(),
    ] {
        assert!(err.to_string().contains("defaults"), "{err}");
    }
}

#[test]
fn the_core_reads_the_root_files_defaults() {
    let vfs = vault("license: MIT\nhomepage: https://root.example\n", &["acme"]);
    build_vault(&vfs, &request("acme")).unwrap();
    let manifest = vfs
        .read_file(Path::new(
            "/v/dist/acme/.claude-plugin/packs/tools/.claude-plugin/plugin.json",
        ))
        .unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
    assert_eq!(manifest["license"], "MIT");
    assert_eq!(manifest["homepage"], "https://root.example");
}

#[test]
fn the_root_files_harnesses_decide_with_no_filter() {
    let vfs = vault("build:\n  harnesses: [claude, codex]\n", &["acme"]);
    build_vault(&vfs, &request("acme")).unwrap();
    assert!(vfs.exists(Path::new("/v/dist/acme/.claude-plugin")));
    assert!(vfs.exists(Path::new("/v/dist/acme/.agents")));
    assert!(!vfs.exists(Path::new("/v/dist/acme/.cursor-plugin")));
    assert!(!vfs.exists(Path::new("/v/dist/acme/.pi")));
}

#[test]
fn the_requests_harnesses_can_narrow_the_root_files_list() {
    let vfs = vault("build:\n  harnesses: [claude, codex]\n", &["acme"]);
    let mut narrowed = request("acme");
    narrowed.options.harnesses = BTreeSet::from(["codex".to_owned()]);
    build_vault(&vfs, &narrowed).unwrap();
    assert!(vfs.exists(Path::new("/v/dist/acme/.agents")));
    assert!(!vfs.exists(Path::new("/v/dist/acme/.claude-plugin")));
}

#[test]
fn the_requests_harnesses_replace_the_root_files_list() {
    let vfs = vault("build:\n  harnesses: [claude]\n", &["acme"]);
    let mut widened = request("acme");
    widened.options.harnesses = BTreeSet::from(["codex".to_owned(), "pi".to_owned()]);
    build_vault(&vfs, &widened).unwrap();
    assert!(vfs.exists(Path::new("/v/dist/acme/.agents")));
    assert!(vfs.exists(Path::new("/v/dist/acme/.pi")));
    assert!(!vfs.exists(Path::new("/v/dist/acme/.claude-plugin")));

    // With no list in the root file, the request still decides.
    let vfs = vault("", &["acme"]);
    let mut narrowed = request("acme");
    narrowed.options.harnesses = BTreeSet::from(["pi".to_owned()]);
    build_vault(&vfs, &narrowed).unwrap();
    assert!(vfs.exists(Path::new("/v/dist/acme/.pi")));
    assert!(!vfs.exists(Path::new("/v/dist/acme/.claude-plugin")));
}

#[test]
fn build_vault_builds_every_marketplace() {
    let vfs = vault("", &["acme", "shop"]);
    let report = build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    let names: Vec<&str> = report
        .marketplaces
        .iter()
        .map(|m| m.marketplace.as_str())
        .collect();
    assert_eq!(names, ["acme", "shop"]);
    assert!(report.marketplaces.iter().all(|m| m.report.changed));
    for m in ["acme", "shop"] {
        assert!(vfs.exists(&Path::new("/v/dist").join(m).join(".claude-plugin")));
    }

    let mut check = VaultRequest::new("/v");
    check.options.mode = ExportMode::Check;
    let report = build_vault(&vfs, &check).unwrap();
    assert!(report.marketplaces.iter().all(|m| !m.report.changed));
}

#[test]
fn a_named_marketplace_is_the_only_one_built() {
    let vfs = vault("", &["acme", "shop"]);
    let loaded = load_vault(
        &vfs,
        Path::new("/v"),
        &BuildScope::Marketplace("shop".into()),
    )
    .unwrap();
    let report = build_vault(
        &vfs,
        &VaultRequest::for_marketplace(&loaded.root, &loaded.marketplaces[0].name),
    )
    .unwrap();
    let names: Vec<&str> = report
        .marketplaces
        .iter()
        .map(|m| m.marketplace.as_str())
        .collect();
    assert_eq!(names, ["shop"]);
    assert!(vfs.exists(Path::new("/v/dist/shop")));
    assert!(!vfs.exists(Path::new("/v/dist/acme")));
}

/// A check can compare with another built folder, as `bump --changed-since`
/// does. A build cannot be pointed anywhere, and one folder cannot stand for
/// several marketplaces.
#[test]
fn a_check_compares_with_another_folder() {
    let vfs = vault("", &["acme", "shop"]);
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    vfs.rename(Path::new("/v/dist/shop"), Path::new("/baseline"))
        .unwrap();

    let mut check = request("shop");
    check.options.mode = ExportMode::Check;
    check.options.compare_with = Some(PathBuf::from("/baseline"));
    let report = build_vault(&vfs, &check).unwrap();
    assert!(!report.marketplaces[0].report.changed);
    // Without it, the check compares with the missing `dist/shop/`.
    check.options.compare_with = None;
    assert!(
        build_vault(&vfs, &check).unwrap().marketplaces[0]
            .report
            .changed
    );

    let mut build = request("shop");
    build.options.compare_with = Some(PathBuf::from("/baseline"));
    let err = build_vault(&vfs, &build).unwrap_err().to_string();
    assert!(err.contains("compare-with"), "{err}");
    assert!(!vfs.exists(Path::new("/v/dist/shop")));

    let mut several = VaultRequest::new("/v");
    several.options.mode = ExportMode::Check;
    several.options.compare_with = Some(PathBuf::from("/baseline"));
    let err = build_vault(&vfs, &several).unwrap_err().to_string();
    assert!(err.contains("compare-with"), "{err}");
    assert!(err.contains("`marketplace`"), "{err}");
}

#[test]
fn compare_with_crosses_on_the_wire() {
    let request: VaultRequest =
        serde_json::from_str(r#"{ "vault_root": "/v", "compare_with": "/baseline" }"#).unwrap();
    assert_eq!(
        request.options.compare_with,
        Some(PathBuf::from("/baseline"))
    );
    let request: VaultRequest = serde_json::from_str(r#"{ "vault_root": "/v" }"#).unwrap();
    assert_eq!(request.options.compare_with, None);
}

fn check() -> VaultRequest {
    let mut check = VaultRequest::new("/v");
    check.options.mode = ExportMode::Check;
    check
}

#[test]
fn a_check_reports_every_drifted_marketplace() {
    let vfs = vault("", &["acme", "shop"]);
    let report = build_vault(&vfs, &check()).unwrap();
    let drifted: Vec<(&str, bool)> = report
        .marketplaces
        .iter()
        .map(|m| (m.marketplace.as_str(), m.report.changed))
        .collect();
    assert_eq!(drifted, [("acme", true), ("shop", true)]);
    assert!(report.refused.is_empty());
    assert!(!vfs.exists(Path::new("/v/dist")));
}

#[test]
fn a_check_reports_every_marketplace_when_two_refuse() {
    let vfs = vault("", &["acme", "shop", "zoo"]);
    // `acme` and `zoo` hold a skill with no description.
    for m in ["acme", "zoo"] {
        write(
            &vfs,
            &format!("/v/marketplaces/{m}/plugins/tools/skills/review/review.md"),
            "---\n---\n\nNo description.\n",
        );
    }
    let report = build_vault(&vfs, &check()).unwrap();
    let [shop] = &report.marketplaces[..] else {
        panic!("{report:?}");
    };
    assert_eq!(shop.marketplace, "shop");
    assert!(shop.report.changed);
    let refused: Vec<&str> = report
        .refused
        .iter()
        .map(|r| r.marketplace.as_str())
        .collect();
    assert_eq!(refused, ["acme", "zoo"]);
    for r in &report.refused {
        assert!(r.token.is_some(), "{r:?}");
    }
    assert!(!vfs.exists(Path::new("/v/dist")));
}

#[test]
fn a_marketplace_that_fails_to_plan_writes_no_marketplace() {
    let vfs = vault("", &["acme", "shop"]);
    // `shop` holds a skill with no description.
    write(
        &vfs,
        "/v/marketplaces/shop/plugins/tools/skills/review/review.md",
        "---\n---\n\nNo description.\n",
    );
    let err = build_vault(&vfs, &VaultRequest::new("/v")).unwrap_err();
    assert!(matches!(err, CoreError::Refused { .. }), "{err}");
    assert!(!vfs.exists(Path::new("/v/dist")));
}

#[test]
fn a_failed_swap_in_the_second_marketplace_rolls_back_the_first() {
    let vfs = vault("", &["acme", "shop"]);
    let failing = FailingRename {
        inner: &vfs,
        to: PathBuf::from("/v/dist/shop/.agents/packs"),
        remaining: Cell::new(1),
    };
    let err = build_vault(&failing, &VaultRequest::new("/v")).unwrap_err();
    assert!(matches!(err, CoreError::SwapFailed(_)), "{err}");
    assert!(err.to_string().contains("rolled back"), "{err}");
    // Neither marketplace holds a built file, and no stage is left.
    assert_eq!(files_under(&vfs, Path::new("/v/dist")), BTreeMap::new());

    // Over a built vault, a failed rebuild leaves both as they were.
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    for m in ["acme", "shop"] {
        write(
            &vfs,
            &format!("/v/marketplaces/{m}/plugins/tools/skills/review/review.md"),
            "---\ndescription: Use it.\n---\n\nRevised.\n",
        );
    }
    let before = files_under(&vfs, Path::new("/v/dist"));
    let failing = FailingRename {
        inner: &vfs,
        to: PathBuf::from("/v/dist/shop/.agents/packs"),
        remaining: Cell::new(1),
    };
    build_vault(&failing, &VaultRequest::new("/v")).unwrap_err();
    assert_eq!(files_under(&vfs, Path::new("/v/dist")), before);
}

#[test]
fn a_harness_no_build_can_render_refuses_every_marketplace() {
    let vfs = vault("", &["acme", "shop"]);
    let mut request = check();
    request.options.harnesses = BTreeSet::from(["windsurf".to_owned()]);
    let report = build_vault(&vfs, &request).unwrap();
    assert!(report.marketplaces.is_empty(), "{report:?}");
    let refused: Vec<(&str, Option<&str>)> = report
        .refused
        .iter()
        .map(|r| (r.marketplace.as_str(), r.token.as_deref()))
        .collect();
    let token = Some(refusal::UNKNOWN_HARNESS.as_str());
    assert_eq!(refused, [("acme", token), ("shop", token)]);
}

/// Plans a build of the vault at `/v`, runs `meanwhile`, then commits.
fn build_with_a_wait(vfs: &MemVfs, meanwhile: impl FnOnce()) -> Result<(), CoreError> {
    let loaded = load_vault(vfs, Path::new("/v"), &BuildScope::Vault).unwrap();
    let planned = plan(vfs, &loaded, &BuildOptions::default()).unwrap();
    meanwhile();
    planned.commit(vfs)
}

#[test]
fn output_changed_between_plan_and_commit_is_refused_and_kept() {
    let added = "/v/dist/acme/.agents/packs/hand/notes.md";
    // A drifted root, then one equal to the render: neither may lose the file.
    for revise in [true, false] {
        let vfs = vault("", &["acme"]);
        build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
        if revise {
            write(
                &vfs,
                "/v/marketplaces/acme/plugins/tools/skills/review/review.md",
                "---\ndescription: Use it.\n---\n\nRevised.\n",
            );
        }
        let before = files_under(&vfs, Path::new("/v/dist"));
        let err = build_with_a_wait(&vfs, || write(&vfs, added, "Mine.\n")).unwrap_err();
        assert_eq!(err.token(), Some(refusal::OUTPUT_CHANGED), "{err}");
        assert!(err.to_string().contains("/v/dist/acme"), "{err}");
        let mut after = files_under(&vfs, Path::new("/v/dist"));
        assert_eq!(after.remove(Path::new(added)), Some(b"Mine.\n".to_vec()));
        assert_eq!(after, before, "revise: {revise}");
    }
}

/// An edit that keeps the size, a delete and an execute-bit flip of a built
/// file are each refused, and leave `dist/` as the change left it.
#[test]
fn a_built_file_changed_between_plan_and_commit_is_refused() {
    let changes: [fn(&MemVfs, &Path); 3] = [
        |vfs, path| {
            let mut bytes = vfs.read_file(path).unwrap();
            bytes[0] ^= 1;
            vfs.write_file(path, &bytes).unwrap();
        },
        |vfs, path| vfs.remove(path).unwrap(),
        |vfs, path| {
            let flipped = !vfs.is_executable(path);
            vfs.set_executable(path, flipped).unwrap();
        },
    ];
    for (n, change) in changes.into_iter().enumerate() {
        let vfs = vault("", &["acme"]);
        build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
        let skill = files_under(&vfs, Path::new("/v/dist/acme/.agents/packs"))
            .into_keys()
            .find(|path| path.ends_with("SKILL.md"))
            .unwrap();
        let mut after_change = None;
        let err = build_with_a_wait(&vfs, || {
            change(&vfs, &skill);
            after_change = Some(files_under(&vfs, Path::new("/v/dist")));
        })
        .unwrap_err();
        assert_eq!(
            err.token(),
            Some(refusal::OUTPUT_CHANGED),
            "change {n}: {err}"
        );
        assert_eq!(
            Some(files_under(&vfs, Path::new("/v/dist"))),
            after_change,
            "change {n}"
        );
    }
}

#[test]
fn an_unchanged_destination_commits_after_the_wait() {
    let vfs = vault("", &["acme"]);
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    write(
        &vfs,
        "/v/marketplaces/acme/plugins/tools/skills/review/review.md",
        "---\ndescription: Use it.\n---\n\nRevised.\n",
    );
    build_with_a_wait(&vfs, || {}).unwrap();
    let skill = files_under(&vfs, Path::new("/v/dist/acme/.agents/packs"))
        .into_iter()
        .find(|(path, _)| path.ends_with("SKILL.md"))
        .unwrap();
    assert!(String::from_utf8(skill.1).unwrap().contains("Revised."));
}

/// Fails the next `remaining` renames onto `to`.
struct FailingRename<'a> {
    inner: &'a MemVfs,
    to: PathBuf,
    remaining: Cell<u32>,
}

impl Vfs for FailingRename<'_> {
    fn read_file(&self, path: &Path) -> Result<Vec<u8>, VfsError> {
        self.inner.read_file(path)
    }
    fn read_dir(&self, path: &Path) -> Result<Vec<DirEntry>, VfsError> {
        self.inner.read_dir(path)
    }
    fn write_file(&self, path: &Path, bytes: &[u8]) -> Result<(), VfsError> {
        self.inner.write_file(path, bytes)
    }
    fn create_dir_all(&self, path: &Path) -> Result<(), VfsError> {
        self.inner.create_dir_all(path)
    }
    fn exists(&self, path: &Path) -> bool {
        self.inner.exists(path)
    }
    fn metadata(&self, path: &Path) -> Result<Metadata, VfsError> {
        self.inner.metadata(path)
    }
    fn is_executable(&self, path: &Path) -> bool {
        self.inner.is_executable(path)
    }
    fn set_executable(&self, path: &Path, yes: bool) -> Result<(), VfsError> {
        self.inner.set_executable(path, yes)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<(), VfsError> {
        if to == self.to && self.remaining.get() > 0 {
            self.remaining.set(self.remaining.get() - 1);
            return Err(VfsError::io(to, std::io::Error::other("injected failure")));
        }
        self.inner.rename(from, to)
    }
    fn remove(&self, path: &Path) -> Result<(), VfsError> {
        self.inner.remove(path)
    }
    fn write_if(
        &self,
        path: &Path,
        bytes: &[u8],
        expect: Expect<'_>,
    ) -> Result<WriteOutcome, VfsError> {
        self.inner.write_if(path, bytes, expect)
    }
    fn write_if_guarantee(&self) -> WriteIfGuarantee {
        self.inner.write_if_guarantee()
    }
}

#[test]
fn a_note_that_is_not_utf8_is_skipped_by_the_scan_and_refused_by_the_build() {
    let vfs = vault("", &["m"]);
    let path = Path::new("/v/marketplaces/m/plugins/tools/skills/review/review.md");
    vfs.create_dir_all(path.parent().unwrap()).unwrap();
    vfs.write_file(path, &[0xff, 0xfe]).unwrap();

    let scan = tradecraft_core::discover::discover_components(&vfs, Path::new("/v")).unwrap();
    assert_eq!(scan.skipped.len(), 1, "{:?}", scan.skipped);
    assert_eq!(scan.skipped[0].reason, "unreadable-note");

    let err = build_vault(&vfs, &VaultRequest::new("/v")).unwrap_err();
    assert_eq!(err.token(), Some(tradecraft_core::refusal::UNREADABLE_NOTE));
}

/// `plan_scanned` reads the container notes from the scan it is given, not
/// from the vault again.
#[test]
fn a_plan_over_a_scan_does_not_scan_again() {
    let vfs = vault("", &["acme"]);
    build_vault(&vfs, &request("acme")).unwrap();
    let loaded = load_vault(&vfs, Path::new("/v"), &BuildScope::Vault).unwrap();
    let scan = discover_in(&vfs, &loaded.layout).unwrap();
    write(
        &vfs,
        "/v/marketplaces/acme/plugins/tools/tools.md",
        "---\nversion: 2.0.0\n---\n",
    );
    let mut options = BuildOptions::default();
    options.mode = ExportMode::Check;
    let changed = |plan: tradecraft_core::VaultPlan| plan.report().marketplaces[0].report.changed;
    assert!(!changed(
        plan_scanned(&vfs, &loaded, &scan, &options).unwrap()
    ));
    assert!(changed(plan(&vfs, &loaded, &options).unwrap()));
}

// --- one plugin ----------------------------------------------------------------

/// A vault with one marketplace, `acme`, of three plugins: `cmds` holds only a
/// command, `kit` only a script, and `tools` a skill and an agent.
fn three_plugins() -> MemVfs {
    let vfs = vault("", &["acme"]);
    for (path, text) in [
        ("cmds/cmds.md", "---\nversion: 1.0.0\n---\n"),
        ("cmds/commands/deploy/deploy.md", SKILL),
        ("kit/kit.md", "---\nversion: 1.0.0\n---\n"),
        ("kit/scripts/run.sh", "echo run\n"),
        ("tools/agents/helper/helper.md", SKILL),
    ] {
        write(&vfs, &format!("/v/marketplaces/acme/plugins/{path}"), text);
    }
    vfs
}

const CLAUDE_CATALOG: &str = "/v/dist/acme/.claude-plugin/marketplace.json";
const CODEX_CATALOG: &str = "/v/dist/acme/.agents/plugins/marketplace.json";

/// A run over the plugin `plugin`, whichever marketplace holds it.
fn plugin_request(plugin: &str, mode: ExportMode) -> VaultRequest {
    let mut request = VaultRequest::new("/v");
    request.scope = BuildScope::new(None, Some(plugin.to_owned()));
    request.options.mode = mode;
    request
}

fn build_plugin(vfs: &MemVfs, plugin: &str) -> ExportReport {
    let mut report = build_vault(vfs, &plugin_request(plugin, ExportMode::Build)).unwrap();
    report.marketplaces.remove(0).report
}

/// Whether a check of `plugin` finds drift.
fn plugin_drifts(vfs: &MemVfs, plugin: &str) -> bool {
    let report = build_vault(vfs, &plugin_request(plugin, ExportMode::Check)).unwrap();
    assert!(report.refused.is_empty(), "{report:?}");
    report.marketplaces[0].report.changed
}

fn dist(vfs: &MemVfs) -> BTreeMap<PathBuf, Vec<u8>> {
    files_under(vfs, Path::new("/v/dist"))
}

/// The plugins the manifest at `path` lists.
fn listed(vfs: &MemVfs, path: &str) -> Vec<String> {
    let manifest: serde_json::Value =
        serde_json::from_slice(&vfs.read_file(Path::new(path)).unwrap()).unwrap();
    let entries = manifest["plugins"].as_array().unwrap();
    entries
        .iter()
        .map(|entry| entry["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn building_each_plugin_gives_the_whole_build() {
    let whole = three_plugins();
    build_vault(&whole, &VaultRequest::new("/v")).unwrap();
    for order in [["cmds", "kit", "tools"], ["tools", "kit", "cmds"]] {
        let vfs = three_plugins();
        for plugin in order {
            assert!(plugin_drifts(&vfs, plugin));
            build_plugin(&vfs, plugin);
            assert!(!plugin_drifts(&vfs, plugin));
        }
        assert_eq!(dist(&vfs), dist(&whole), "{order:?}");
    }
}

#[test]
fn a_plugin_build_into_an_empty_folder_lists_only_that_plugin() {
    let vfs = three_plugins();
    build_plugin(&vfs, "tools");
    for catalog in [CLAUDE_CATALOG, CODEX_CATALOG] {
        assert_eq!(listed(&vfs, catalog), ["tools"]);
    }
    assert!(!vfs.exists(Path::new("/v/dist/acme/.claude-plugin/packs/kit")));

    // Codex carries no commands, so it gets neither a pack nor a manifest.
    let vfs = three_plugins();
    build_plugin(&vfs, "cmds");
    assert_eq!(listed(&vfs, CLAUDE_CATALOG), ["cmds"]);
    assert!(!vfs.exists(Path::new("/v/dist/acme/.agents")));
    assert!(!plugin_drifts(&vfs, "cmds"));
}

/// Every plugin and the marketplace note change; only what `kit` owns moves.
#[test]
fn a_plugin_build_changes_only_its_packs_and_its_entries() {
    let vfs = three_plugins();
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    let before = dist(&vfs);
    for (path, text) in [
        ("acme.md", "---\ndescription: New.\n---\n"),
        ("plugins/cmds/cmds.md", "---\ndescription: New cmds.\n---\n"),
        (
            "plugins/kit/kit.md",
            "---\nversion: 1.0.0\ndescription: New kit.\n---\n",
        ),
        ("plugins/kit/scripts/run.sh", "echo again\n"),
        (
            "plugins/tools/tools.md",
            "---\ndescription: New tools.\n---\n",
        ),
    ] {
        write(&vfs, &format!("/v/marketplaces/acme/{path}"), text);
    }
    build_plugin(&vfs, "kit");

    let after = dist(&vfs);
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        after.keys().collect::<Vec<_>>()
    );
    for (path, bytes) in &after {
        let path_text = path.to_str().unwrap();
        if path_text.contains("/packs/kit/") {
            continue;
        }
        let was = String::from_utf8(before[path].clone()).unwrap();
        let is = String::from_utf8(bytes.clone()).unwrap();
        if path_text.ends_with("/marketplace.json") && !path_text.contains("/.agents/") {
            assert_eq!(was.lines().count(), is.lines().count());
            let moved: Vec<&str> = is
                .lines()
                .zip(was.lines())
                .filter(|(is, was)| is != was)
                .map(|(is, _)| is.trim())
                .collect();
            assert_eq!(moved.len(), 1, "{moved:?}");
            assert!(moved[0].contains("New kit."), "{moved:?}");
        } else {
            assert_eq!(was, is, "{path_text}");
        }
    }
    assert!(!plugin_drifts(&vfs, "kit"));
    assert!(plugin_drifts(&vfs, "tools"));
    assert!(plugin_drifts(&vfs, "cmds"));
}

#[test]
fn a_plugin_check_ignores_drift_and_stale_packs_of_the_others() {
    let vfs = three_plugins();
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    write(
        &vfs,
        "/v/marketplaces/acme/plugins/tools/skills/review/review.md",
        "---\ndescription: Use it.\n---\n\nRevised.\n",
    );
    write(
        &vfs,
        "/v/dist/acme/.claude-plugin/packs/gone/old.md",
        "Old.\n",
    );
    assert!(plugin_drifts(&vfs, "tools"));
    assert!(!plugin_drifts(&vfs, "kit"));
    let before = dist(&vfs);
    assert!(!build_plugin(&vfs, "kit").changed);
    assert_eq!(dist(&vfs), before);

    // A stray file in its own pack is drift, and a build removes it.
    let stray = "/v/dist/acme/.claude-plugin/packs/kit/old.md";
    write(&vfs, stray, "Old.\n");
    assert!(plugin_drifts(&vfs, "kit"));
    build_plugin(&vfs, "kit");
    assert!(!vfs.exists(Path::new(stray)));
}

#[test]
fn a_plugin_build_refuses_what_a_whole_build_refuses() {
    for body in ["Run /[[nowhere]].", "Read [[../../kit/scripts/run.sh]]."] {
        let vfs = three_plugins();
        write(
            &vfs,
            "/v/marketplaces/acme/plugins/tools/skills/review/review.md",
            &format!("---\ndescription: Use it.\n---\n\n{body}\n"),
        );
        let whole = build_vault(&vfs, &VaultRequest::new("/v")).unwrap_err();
        let one = build_vault(&vfs, &plugin_request("kit", ExportMode::Build)).unwrap_err();
        assert!(whole.token().is_some(), "{whole}");
        assert_eq!(one.to_string(), whole.to_string());
        assert!(!vfs.exists(Path::new("/v/dist")));
    }
}

/// A plugin that no longer has anything a harness carries loses its pack and
/// its entry there, and the others keep theirs.
#[test]
fn a_plugin_a_harness_stops_carrying_leaves_its_tree() {
    let vfs = three_plugins();
    let skill = "/v/marketplaces/acme/plugins/cmds/skills/extra";
    write(&vfs, &format!("{skill}/extra.md"), SKILL);
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    assert_eq!(listed(&vfs, CODEX_CATALOG), ["cmds", "kit", "tools"]);
    vfs.remove(Path::new(skill)).unwrap();
    assert!(plugin_drifts(&vfs, "cmds"));
    build_plugin(&vfs, "cmds");
    assert_eq!(listed(&vfs, CODEX_CATALOG), ["kit", "tools"]);
    assert!(!vfs.exists(Path::new("/v/dist/acme/.agents/packs/cmds")));
    assert_eq!(listed(&vfs, CLAUDE_CATALOG), ["cmds", "kit", "tools"]);
    let mut check = VaultRequest::new("/v");
    check.options.mode = ExportMode::Check;
    assert!(
        !build_vault(&vfs, &check).unwrap().marketplaces[0]
            .report
            .changed
    );
}

/// The rest of a manifest keeps its bytes, laid out by hand or not.
#[test]
fn the_rest_of_a_manifest_keeps_its_bytes() {
    let vfs = three_plugins();
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    let by_hand = "{\"name\":\"acme\", \"x\": 1.50,\n\"plugins\": [ {\"name\":\"zed\",  \"a\":1} ] , \"y\":[]}";
    write(&vfs, CLAUDE_CATALOG, by_hand);
    build_plugin(&vfs, "kit");
    let text = String::from_utf8(vfs.read_file(Path::new(CLAUDE_CATALOG)).unwrap()).unwrap();
    assert!(
        text.starts_with("{\"name\":\"acme\", \"x\": 1.50,\n\"plugins\": ["),
        "{text}"
    );
    assert!(
        text.ends_with(",\n    {\"name\":\"zed\",  \"a\":1}\n  ] , \"y\":[]}"),
        "{text}"
    );
    assert_eq!(listed(&vfs, CLAUDE_CATALOG), ["kit", "zed"]);
    assert!(!plugin_drifts(&vfs, "kit"));

    for broken in ["not json", "[]", "{\"plugins\": {}}"] {
        write(&vfs, CLAUDE_CATALOG, broken);
        let before = dist(&vfs);
        let err = build_vault(&vfs, &plugin_request("kit", ExportMode::Build)).unwrap_err();
        assert_eq!(err.token(), Some(refusal::FOREIGN_TREE), "{err}");
        assert_eq!(dist(&vfs), before);
    }
}

/// `kit` has no skill, so its pack has no generated-file marker. The packs
/// beside it show this vault built here; with none, the pack is not ours.
#[test]
fn a_pack_is_foreign_only_where_this_vault_never_built() {
    let old = "/v/dist/acme/.claude-plugin/packs/kit/scripts/old.sh";
    let vfs = three_plugins();
    build_vault(&vfs, &VaultRequest::new("/v")).unwrap();
    write(&vfs, old, "echo old\n");
    build_plugin(&vfs, "kit");
    assert!(!vfs.exists(Path::new(old)));

    let vfs = three_plugins();
    write(&vfs, old, "echo old\n");
    let err = build_vault(&vfs, &plugin_request("kit", ExportMode::Build)).unwrap_err();
    assert_eq!(err.token(), Some(refusal::FOREIGN_TREE), "{err}");
    // Another plugin does not own that pack, so it builds.
    build_plugin(&vfs, "tools");
    assert!(vfs.exists(Path::new(old)));
}

#[test]
fn a_plugin_report_speaks_only_of_that_plugin() {
    let vfs = three_plugins();
    let report = build_plugin(&vfs, "kit");
    assert_eq!(report.checked, 0);
    assert_eq!(report.warnings, []);
    for unit in &report.units {
        match unit {
            ExportUnit::Plugin { name, .. } => assert_eq!(name, "kit"),
            ExportUnit::Manifest { .. } => {}
            other => panic!("{other:?}"),
        }
    }
    // `tools` has no version, and its agent goes in no pack.
    let report = build_plugin(&vfs, "tools");
    assert_eq!(report.checked, 1);
    assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
    assert!(matches!(
        report.units[0],
        ExportUnit::NotCarried { root: None, .. }
    ));
}

#[test]
fn a_plugin_scope_finds_its_marketplace() {
    let vfs = vault("", &["acme", "shop"]);
    write(
        &vfs,
        "/v/marketplaces/shop/plugins/solo/solo.md",
        "---\n---\n",
    );
    let load = |marketplace: Option<&str>, plugin: &str| {
        let scope = BuildScope::new(marketplace.map(str::to_owned), Some(plugin.to_owned()));
        load_vault(&vfs, Path::new("/v"), &scope)
    };
    for (marketplace, plugin) in [(None, "solo"), (Some("shop"), "tools")] {
        let loaded = load(marketplace, plugin).unwrap();
        assert_eq!(loaded.marketplaces.len(), 1);
        assert_eq!(loaded.marketplaces[0].name, "shop");
        assert_eq!(loaded.plugin.as_deref(), Some(plugin));
    }
    for (marketplace, plugin, token) in [
        (None, "tools", refusal::AMBIGUOUS_PLUGIN),
        (None, "nope", refusal::UNKNOWN_PLUGIN),
        (Some("acme"), "solo", refusal::UNKNOWN_PLUGIN),
        (Some("mall"), "solo", refusal::UNKNOWN_MARKETPLACE),
    ] {
        let err = load(marketplace, plugin).unwrap_err();
        assert_eq!(err.token(), Some(token), "{err}");
    }
}

#[test]
fn a_scope_crosses_on_the_wire_as_two_keys() {
    for (keys, scope) in [
        ("", BuildScope::Vault),
        (
            r#", "marketplace": "m""#,
            BuildScope::new(Some("m".to_owned()), None),
        ),
        (
            r#", "plugin": "p""#,
            BuildScope::new(None, Some("p".to_owned())),
        ),
        (
            r#", "marketplace": "m", "plugin": "p""#,
            BuildScope::new(Some("m".to_owned()), Some("p".to_owned())),
        ),
    ] {
        let json = format!(r#"{{ "vault_root": "/v"{keys} }}"#);
        let request: VaultRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(request.scope, scope);
        let back = serde_json::to_string(&request).unwrap();
        let again: VaultRequest = serde_json::from_str(&back).unwrap();
        assert_eq!(again.scope, scope);
    }
    // A load reads a whole marketplace, so it takes no plugin.
    let err = serde_json::from_str::<LoadRequest>(r#"{ "vault_root": "/v", "plugin": "p" }"#);
    assert!(err.unwrap_err().to_string().contains("plugin"));
}
