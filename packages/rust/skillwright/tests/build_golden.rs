//! Every harness's build of the fixture vaults, pinned file by file.
//!
//! Each fixture vault is copied to a temporary folder and built there. Each
//! listing under `tests/fixtures/golden/` is a sorted `path  sha256` line per
//! file under the copy's `dist/`. A change to what a build writes shows here first.
//! When the change is meant, refresh the listings from `packages/rust` with
//! `TRADECRAFT_BLESS=1 cargo test -p skillwright --test build_golden`.

mod common;

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use common::{copy_tree, fixture, tree};
use sha2::{Digest, Sha256};
use tradecraft_core::{NativeVfs, VaultRequest, build_vault};

/// Every file under `root` as a sorted `path  sha256` listing.
fn listing(root: &Path) -> String {
    // By the written path, so the order is the same on every system.
    let mut files: Vec<(String, _)> = tree(root)
        .into_iter()
        .map(|file| (file.to_string_lossy().replace('\\', "/"), root.join(file)))
        .collect();
    files.sort();
    let mut text = String::new();
    for (file, path) in files {
        let hash = Sha256::digest(fs::read(path).unwrap());
        writeln!(text, "{file}  {hash:x}").unwrap();
    }
    text
}

/// The files under `root` with an execute bit. Windows has none.
fn executables(root: &Path) -> Vec<std::path::PathBuf> {
    let mut files = tree(root);
    files.retain(|file| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let meta = fs::metadata(root.join(file)).unwrap();
            meta.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        {
            let _ = file;
            false
        }
    });
    files
}

#[test]
fn every_harness_builds_the_committed_tree() {
    let bless = std::env::var_os("TRADECRAFT_BLESS").is_some();
    for (vault, markets) in [
        ("freeform-vault", &["acme", "labs"][..]),
        ("vault", &["studio"][..]),
        ("identity-vault", &["guild"][..]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join(vault);
        copy_tree(&fixture(vault), &root);
        let run = common::run(&["build", "--yes", "--quiet"], &root);
        assert_eq!(run.code, 0, "{vault}: {}", run.stderr);
        let generated = listing(&root.join("dist"));
        for market in markets {
            for root in [".claude-plugin/", ".agents/", ".cursor-plugin/", ".pi/"] {
                assert!(
                    generated.contains(&format!("{market}/{root}")),
                    "{vault} built nothing under dist/{market}/{root}"
                );
            }
        }
        let golden = fixture("golden").join(format!("{vault}.txt"));
        if bless {
            fs::create_dir_all(golden.parent().unwrap()).unwrap();
            fs::write(&golden, &generated).unwrap();
        }
        let committed = fs::read_to_string(&golden).unwrap();
        assert!(
            committed == generated,
            "{vault}'s build drifted from {}; see this test's module doc.\n{generated}",
            golden.display()
        );
    }
}

/// The CLI and a host that calls the core itself agree on what a build of one
/// marketplace means: the same files, bytes and execute bits.
#[test]
fn the_cli_and_a_host_request_render_identical_trees() {
    let dir = tempfile::tempdir().unwrap();
    let [cli, host] = ["cli", "host"].map(|side| {
        let root = dir.path().join(side);
        copy_tree(&fixture("freeform-vault"), &root);
        root
    });
    let run = common::run(&["build", "--marketplace", "acme", "--yes"], &cli);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(!cli.join("dist/labs").exists());
    build_vault(&NativeVfs, &VaultRequest::for_marketplace(&host, "acme")).unwrap();

    let [cli, host] = [cli, host].map(|root| root.join("dist/acme"));
    assert_eq!(listing(&cli), listing(&host));
    assert_eq!(executables(&cli), executables(&host));
    if cfg!(unix) {
        assert!(!executables(&cli).is_empty(), "the fixture ships a script");
    }
}
