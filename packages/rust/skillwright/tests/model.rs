//! `skillwright model`: the document, pinned, and what it refuses.
//!
//! `fixtures/golden/model-vault.json` is the document of `model-vault`.
//! `packages/ts/tradecraft-wasm/tests/load-model.test.ts` compares the wasm
//! package's with the same file, so the two cannot differ. When a change to
//! it is meant, refresh it from `packages/rust` with
//! `TRADECRAFT_BLESS=1 cargo test -p skillwright --test model`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use common::{Run, copy_tree, fixture, run, tree, vault_str};
use serde_json::Value;

/// `model` over the fixture `name`, which it must not write to.
fn model(name: &str, more: &[&str]) -> Run {
    let vault = vault_str(&fixture(name));
    let argv = [&["model", "--vault", &vault][..], more].concat();
    run(&argv, Path::new("/"))
}

fn parsed(run: &Run) -> Value {
    assert_eq!(run.code, 0, "{}", run.stderr);
    serde_json::from_str(&run.stdout).unwrap()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().unwrap()
}

/// The skills and commands of a plugin.
fn components(plugin: &Value) -> impl Iterator<Item = &Value> {
    list(plugin, "skills")
        .iter()
        .chain(list(plugin, "commands"))
}

#[test]
fn the_document_is_the_committed_one() {
    let before = tree(&fixture("model-vault"));
    let ran = model("model-vault", &[]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert!(ran.stderr.contains("missing-version"), "{}", ran.stderr);
    assert_eq!(tree(&fixture("model-vault")), before, "it wrote a file");

    let golden = fixture("golden").join("model-vault.json");
    if std::env::var_os("TRADECRAFT_BLESS").is_some() {
        fs::write(&golden, &ran.stdout).unwrap();
    }
    assert!(
        fs::read_to_string(&golden).unwrap() == ran.stdout,
        "the document drifted from {}; see this test's module doc.\n{}",
        golden.display(),
        ran.stdout
    );
}

/// Writing the segments back out gives each file of the Claude Code pack:
/// every link and call reaches a path and a component of the document, and
/// nothing a build ships is missing from it.
#[test]
fn the_segments_hold_everything_the_build_writes() {
    let dir = tempfile::tempdir().unwrap();
    let vault = dir.path().join("vault");
    copy_tree(&fixture("model-vault"), &vault);
    let built = run(&["build", "--yes", "--quiet"], &vault);
    assert_eq!(built.code, 0, "{}", built.stderr);

    let model = parsed(&run(&["model"], &vault));
    let calls: BTreeMap<String, &str> = list(&model, "plugins")
        .iter()
        .flat_map(|plugin| {
            components(plugin).map(|c| {
                let id = format!("{}:{}:{}", plugin["name"], c["name"], c["kind"]);
                (id, c["resolved"]["invocations"]["claude"].as_str().unwrap())
            })
        })
        .collect();

    let mut kinds = BTreeSet::new();
    for plugin in list(&model, "plugins") {
        let mut files: Vec<(&str, &Value)> = Vec::new();
        for file in list(plugin, "files").iter().chain(list(plugin, "shared")) {
            files.push((file["path"].as_str().unwrap(), &file["body"]));
        }
        for component in components(plugin) {
            let resolved = &component["resolved"];
            files.push((resolved["path"].as_str().unwrap(), &resolved["body"]));
            for file in list(resolved, "files") {
                files.push((file["path"].as_str().unwrap(), &file["body"]));
            }
        }
        let paths: BTreeSet<PathBuf> = files.iter().map(|(path, _)| PathBuf::from(path)).collect();
        let pack = vault
            .join("dist/acme/.claude-plugin/packs")
            .join(plugin["name"].as_str().unwrap());
        let mut shipped: BTreeSet<PathBuf> = tree(&pack).into_iter().collect();
        assert!(shipped.remove(Path::new(".claude-plugin/plugin.json")));
        assert_eq!(paths, shipped);

        for (path, body) in files {
            let Some(segments) = body.as_array() else {
                continue;
            };
            let mut text = String::new();
            for segment in segments {
                let field = |key: &str| segment[key].as_str().unwrap();
                kinds.insert(field("type").to_owned());
                match field("type") {
                    "link" => {
                        assert!(paths.contains(Path::new(field("path"))), "{segment}");
                        let to = markdown_link::relative_link(path, field("path"), None);
                        let href = format!("{to}{}", field("suffix"));
                        text += &match field("form") {
                            "link" => format!("[{}]({href})", field("label")),
                            "image" => format!("![{}]({href})", field("label")),
                            _ => href,
                        };
                    }
                    "call" => {
                        let to = &segment["target"];
                        text += calls[&format!("{}:{}:{}", to["plugin"], to["name"], to["kind"])];
                    }
                    "plugin_root" => {
                        assert!(paths.contains(Path::new(field("path"))), "{segment}");
                        text += &format!("${{CLAUDE_PLUGIN_ROOT}}/{}", field("path"));
                    }
                    _ => text += field("text"),
                }
            }
            let built = fs::read_to_string(pack.join(path)).unwrap();
            assert!(built.contains(text.trim()), "{path}:\n{text}\n---\n{built}");
        }
    }
    let every = ["call", "link", "literal", "plugin_root", "text"];
    assert_eq!(kinds, every.map(str::to_owned).into());
}

/// A component no harness here carries is listed with `resolved: null`.
#[test]
fn a_component_that_was_not_resolved_says_so() {
    let model = parsed(&model("model-vault", &["--harness", "pi"]));
    assert_eq!(model["harnesses"], serde_json::json!(["pi"]));
    let craft = &model["plugins"][0];
    let ship = &craft["commands"][0];
    assert_eq!(ship["name"], "ship");
    assert_eq!(ship["description"], "Cuts a release.");
    assert_eq!(ship["resolved"], Value::Null);
    assert_eq!(
        craft["skills"][1]["resolved"]["invocations"],
        serde_json::json!({ "pi": "/skill:craft-review" })
    );
    assert_eq!(model["uncarried"][0]["resolved"], Value::Null);
}

#[test]
fn a_vault_of_two_marketplaces_needs_a_name() {
    let ran = model("freeform-vault", &[]);
    assert_eq!((ran.code, ran.stdout.as_str()), (2, ""));
    assert!(
        ran.stderr
            .starts_with("model failed: ambiguous-marketplace"),
        "{}",
        ran.stderr
    );
    let one = parsed(&model("freeform-vault", &["--marketplace", "labs"]));
    assert_eq!(one["name"], "labs");
}

/// Each case breaks the vault another way: in the layout, in the load, and
/// only when one harness's pack is written.
#[test]
fn what_check_refuses_is_refused_with_the_same_reason_and_code() {
    let skill = "marketplaces/acme/plugins/extra/skills/notes/notes.md";
    for (file, text, token) in [
        ("marketplaces/acme/stray.md", "Stray.\n", "layout"),
        (
            skill,
            "---\ndescription: N.\n---\n\nRun /[[absent]].\n",
            "skill-call-unresolved",
        ),
        (skill, "---\n---\n\nNotes.\n", "missing-description"),
        (
            skill,
            "---\ndescription: N.\n---\n\nRun /[[craft:ship]].\n",
            "skill-call-not-shipped",
        ),
        (
            "skillwright.md",
            "---\nbuild:\n  out: dist\n---\n",
            "`build.out`",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        copy_tree(&fixture("model-vault"), dir.path());
        fs::write(dir.path().join(file), text).unwrap();
        let [check, model] = ["check", "model"].map(|verb| run(&[verb], dir.path()));
        assert!(check.stderr.contains(token), "{token}: {}", check.stderr);
        assert_eq!((check.code, model.code), (2, 2), "{token}");
        assert_eq!(model.stdout, "", "{token}");
        assert_eq!(
            check.stderr.replace("check failed:", "model failed:"),
            model.stderr
        );
    }
}

/// The output folder is no part of the vault, so a tree there that a build
/// would refuse to replace does not stop the document.
#[test]
fn the_output_folder_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    copy_tree(&fixture("model-vault"), dir.path());
    let pack = dir.path().join("dist/acme/.claude-plugin/packs/mine");
    fs::create_dir_all(&pack).unwrap();
    fs::write(pack.join("mine.md"), "By hand.\n").unwrap();
    let check = run(&["check"], dir.path());
    assert!(check.stderr.contains("foreign-tree"), "{}", check.stderr);
    parsed(&run(&["model"], dir.path()));
}
