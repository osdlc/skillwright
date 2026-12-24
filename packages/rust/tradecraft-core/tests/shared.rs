//! The marketplace's `shared/` (spec section 3 rule 18 and section 4 rule 3):
//! one file several plugins embed, link or name, shipped in each pack that
//! uses it. Every vault has marketplace `acme` and plugins `craft` and `sdlc`,
//! each with one skill.

use std::path::Path;

use tradecraft_core::{CoreError, ExportMode, MemVfs, VaultReport, VaultRequest, Vfs, build_vault};

/// Each harness's name and packs folder.
const PACKS: [(&str, &str); 4] = [
    ("claude", "dist/acme/.claude-plugin/packs"),
    ("codex", "dist/acme/.agents/packs"),
    ("cursor", "dist/acme/.cursor-plugin/packs"),
    ("pi", "dist/acme/.pi/packs"),
];
const CLAUDE: &str = PACKS[0].1;
const CODEX: &str = PACKS[1].1;
const CURSOR: &str = PACKS[2].1;

const RULE: &str = "---\ntitle: Attribution\n---\n# Attribution\n\nIntro.\n\n## Rule\n\nSign \
                    your work.\n";

fn put(vfs: &MemVfs, rel: &str, text: &str) {
    let path = Path::new("/v").join(rel);
    vfs.create_dir_all(path.parent().unwrap()).unwrap();
    vfs.write_file(&path, text.as_bytes()).unwrap();
}

fn note(body: &str) -> String {
    format!("---\ndescription: Use it.\n---\n\n{body}\n")
}

/// A vault whose skill `craft/commit` holds `craft` and `sdlc/task` holds
/// `sdlc`, plus `files` under the marketplace folder.
fn vault(craft: &str, sdlc: &str, files: &[(&str, &str)]) -> MemVfs {
    let vfs = MemVfs::new();
    put(&vfs, "skillwright.md", "---\n---\n");
    put(&vfs, "marketplaces/acme/acme.md", "---\n---\n");
    for (plugin, skill, body) in [("craft", "commit", craft), ("sdlc", "task", sdlc)] {
        let dir = format!("marketplaces/acme/plugins/{plugin}");
        put(
            &vfs,
            &format!("{dir}/{plugin}.md"),
            "---\nversion: 1.0.0\n---\n",
        );
        put(
            &vfs,
            &format!("{dir}/skills/{skill}/{skill}.md"),
            &note(body),
        );
    }
    for (path, text) in files {
        put(&vfs, &format!("marketplaces/acme/{path}"), text);
    }
    vfs
}

fn run(vfs: &dyn Vfs, harnesses: &[&str], mode: ExportMode) -> Result<VaultReport, CoreError> {
    let mut request = VaultRequest::for_marketplace(Path::new("/v"), "acme");
    request.options.harnesses = harnesses.iter().map(|h| (*h).to_owned()).collect();
    request.options.mode = mode;
    build_vault(vfs, &request)
}

fn build(vfs: &dyn Vfs) {
    let report = run(vfs, &[], ExportMode::Build).unwrap();
    assert!(report.refused.is_empty(), "{:?}", report.refused);
}

fn refusal(vfs: &dyn Vfs) -> String {
    run(vfs, &[], ExportMode::Build).unwrap_err().to_string()
}

fn holds(message: &str, parts: &[&str]) {
    for part in parts {
        assert!(message.contains(part), "no `{part}`: {message}");
    }
}

fn read(vfs: &dyn Vfs, rel: &str) -> String {
    String::from_utf8(vfs.read_file(&Path::new("/v").join(rel)).unwrap()).unwrap()
}

fn exists(vfs: &dyn Vfs, rel: &str) -> bool {
    vfs.exists(&Path::new("/v").join(rel))
}

#[test]
fn one_note_embedded_in_two_plugins_ships_in_each_pack() {
    let vfs = vault(
        "![[attribution#Rule]]",
        "Before.\n\n![[attribution#Rule]]",
        &[("shared/references/attribution.md", RULE)],
    );
    build(&vfs);
    for (harness, packs) in PACKS {
        let prefix = |plugin: &str| match harness {
            "cursor" | "pi" => format!("{plugin}-"),
            _ => String::new(),
        };
        for (plugin, skill) in [("craft", "commit"), ("sdlc", "task")] {
            let folder = format!("{}{skill}", prefix(plugin));
            let text = read(&vfs, &format!("{packs}/{plugin}/skills/{folder}/SKILL.md"));
            assert!(text.contains("## Rule\n\nSign your work."), "{text}");
            assert!(!text.contains("Intro."), "{text}");
            assert_eq!(
                read(&vfs, &format!("{packs}/{plugin}/references/attribution.md")),
                RULE
            );
        }
    }
}

#[test]
fn a_link_by_name_or_by_path_points_at_the_packs_own_copy() {
    let vfs = vault(
        "See [[attribution]].",
        "See [the rule](../../../../shared/references/attribution.md#rule).",
        &[("shared/references/attribution.md", RULE)],
    );
    build(&vfs);
    let craft = read(&vfs, &format!("{CLAUDE}/craft/skills/commit/SKILL.md"));
    holds(&craft, &["[attribution](../../references/attribution.md)"]);
    let sdlc = read(&vfs, &format!("{CURSOR}/sdlc/skills/sdlc-task/SKILL.md"));
    holds(&sdlc, &["[the rule](../../references/attribution.md#rule)"]);
}

#[test]
fn a_shared_file_ships_only_in_the_packs_that_use_it() {
    let vfs = vault(
        "See [[attribution]].",
        "Nothing.",
        &[
            ("shared/references/attribution.md", RULE),
            (
                "shared/references/unused.md",
                "Unused, with a [[dead link]].\n",
            ),
        ],
    );
    build(&vfs);
    assert!(exists(
        &vfs,
        &format!("{CLAUDE}/craft/references/attribution.md")
    ));
    assert!(!exists(&vfs, &format!("{CLAUDE}/sdlc/references")));
    assert!(!exists(
        &vfs,
        &format!("{CLAUDE}/craft/references/unused.md")
    ));
}

#[test]
fn shared_files_bring_the_shared_files_they_use_even_in_a_loop() {
    let vfs = vault(
        "![[one]]",
        "Nothing.",
        &[
            ("shared/references/one.md", "One, then [[two]].\n"),
            (
                "shared/references/deep/two.md",
                "Back to [[one]]. Run `${PLUGIN_ROOT}/scripts/sign.sh`. ![[logo.svg]]\n",
            ),
            ("shared/scripts/sign.sh", "#!/bin/sh\n"),
            ("shared/assets/logo.svg", "<svg/>\n"),
        ],
    );
    build(&vfs);
    let pack = format!("{CODEX}/craft");
    holds(
        &read(&vfs, &format!("{pack}/skills/commit/SKILL.md")),
        &["One, then [two](../../references/deep/two.md)."],
    );
    holds(
        &read(&vfs, &format!("{pack}/references/deep/two.md")),
        &[
            "[one](../one.md)",
            "`../../scripts/sign.sh`",
            "![logo.svg](../../assets/logo.svg)",
        ],
    );
    assert_eq!(
        read(&vfs, &format!("{pack}/scripts/sign.sh")),
        "#!/bin/sh\n"
    );
    assert_eq!(read(&vfs, &format!("{pack}/assets/logo.svg")), "<svg/>\n");
}

#[test]
fn a_shared_note_may_embed_another() {
    let vfs = vault(
        "![[outer]]",
        "Nothing.",
        &[
            ("shared/references/outer.md", "Outer.\n\n![[inner]]\n"),
            ("shared/references/inner.md", "Inner.\n"),
        ],
    );
    build(&vfs);
    for file in ["skills/commit/SKILL.md", "references/outer.md"] {
        holds(
            &read(&vfs, &format!("{CLAUDE}/craft/{file}")),
            &["Outer.\n\nInner."],
        );
    }
}

#[test]
fn a_plugins_own_reference_may_use_a_shared_file() {
    let vfs = vault(
        "Nothing.",
        "Nothing.",
        &[
            ("plugins/craft/references/own.md", "See [[attribution]].\n"),
            ("shared/references/attribution.md", RULE),
        ],
    );
    build(&vfs);
    holds(
        &read(&vfs, &format!("{CLAUDE}/craft/references/own.md")),
        &["[attribution](attribution.md)"],
    );
    assert!(exists(
        &vfs,
        &format!("{CLAUDE}/craft/references/attribution.md")
    ));
}

#[test]
fn a_plugins_own_file_comes_before_a_shared_one() {
    let vfs = vault(
        "![[tone]] `${PLUGIN_ROOT}/scripts/sign.sh`",
        "![[tone]]",
        &[
            ("plugins/craft/references/tone.md", "Craft's tone.\n"),
            ("plugins/craft/scripts/sign.sh", "craft\n"),
            ("shared/references/tone.md", "Everyone's tone.\n"),
            ("shared/scripts/sign.sh", "shared\n"),
        ],
    );
    build(&vfs);
    holds(
        &read(&vfs, &format!("{CLAUDE}/craft/skills/commit/SKILL.md")),
        &["Craft's tone."],
    );
    assert_eq!(
        read(&vfs, &format!("{CLAUDE}/craft/scripts/sign.sh")),
        "craft\n"
    );
    holds(
        &read(&vfs, &format!("{CLAUDE}/sdlc/skills/task/SKILL.md")),
        &["Everyone's tone."],
    );
}

#[test]
fn a_shared_file_landing_on_the_plugins_own_is_an_error_naming_both() {
    for own in [
        "references/tone.md",
        "references/Tone.md",
        "references/tone.md/x.md",
    ] {
        let vfs = vault(
            "See [[../../../../shared/references/tone.md]].",
            "Nothing.",
            &[
                (&format!("plugins/craft/{own}"), "Craft's.\n"),
                ("shared/references/tone.md", "Everyone's.\n"),
            ],
        );
        holds(
            &refusal(&vfs),
            &[
                "path-collision",
                "marketplaces/acme/shared/references/tone.md",
                &format!("marketplaces/acme/plugins/craft/{own}"),
            ],
        );
    }
}

#[test]
fn a_shared_file_does_not_reach_into_a_plugin() {
    let own = ("plugins/craft/references/own.md", "Own.\n");
    let by_name = vault(
        "![[one]]",
        "Nothing.",
        &[own, ("shared/references/one.md", "See [[own]].\n")],
    );
    holds(
        &refusal(&by_name),
        &["link-unresolved", "shared/references/one.md", "[[own]]"],
    );
    let written = "../../plugins/craft/references/own.md";
    let by_path = vault(
        "![[one]]",
        "Nothing.",
        &[
            own,
            (
                "shared/references/one.md",
                &format!("See [x]({written}).\n"),
            ),
        ],
    );
    holds(
        &refusal(&by_path),
        &["link-out-of-scope", written, "names a file in a plugin"],
    );
}

#[test]
fn a_plugin_root_path_in_a_shared_file_names_only_shared_files() {
    let written = "${PLUGIN_ROOT}/scripts/sign.sh";
    let text = format!("Run `{written}`.\n");
    let rule = ("shared/references/rule.md", text.as_str());
    let own = ("plugins/craft/scripts/sign.sh", "craft\n");
    let shared = ("shared/scripts/sign.sh", "shared\n");

    // Linked or embedded, craft's script is not the one the text means.
    for body in ["See [[rule]].", "![[rule]]"] {
        let only_own = vault(body, "Nothing.", &[rule, own]);
        holds(&refusal(&only_own), &["link-out-of-scope", rule.0, written]);
        let both = vault(body, "Nothing.", &[rule, own, shared]);
        holds(&refusal(&both), &["path-collision", own.0, shared.0]);
    }
}

#[test]
fn a_file_in_another_plugin_is_refused_saying_to_move_it() {
    let hint = "move it to `marketplaces/acme/shared/references/`";
    let file = ("plugins/craft/references/attribution.md", RULE);
    for written in [
        "![[attribution]]",
        "[[attribution]]",
        "![[../../../craft/references/attribution.md]]",
    ] {
        let vfs = vault("Nothing.", written, &[file]);
        holds(&refusal(&vfs), &[written, file.0, hint]);
    }
}

#[test]
fn a_shared_file_only_a_command_uses_ships_only_where_commands_do() {
    let vfs = vault(
        "Nothing.",
        "Nothing.",
        &[
            ("plugins/craft/commands/ship/ship.md", &note("![[one]]")),
            ("shared/references/one.md", "See [[two]].\n"),
            ("shared/references/two.md", "Then /[[ship]].\n"),
        ],
    );
    build(&vfs);
    for (harness, packs) in PACKS {
        for file in ["one.md", "two.md"] {
            assert_eq!(
                exists(&vfs, &format!("{packs}/craft/references/{file}")),
                harness == "claude",
                "{harness} {file}"
            );
        }
        // A check of one harness sees what the build of all four wrote.
        let report = run(&vfs, &[harness], ExportMode::Check).unwrap();
        let json = serde_json::to_value(&report).unwrap().to_string();
        assert!(!json.contains(r#""status":"differs""#), "{harness}: {json}");
    }
}

#[test]
fn a_hook_may_run_a_shared_script() {
    let hooks = r#"{"hooks": {"SessionStart": [{"hooks": [{"command": "${PLUGIN_ROOT}/scripts/start.sh"}]}]}}"#;
    let vfs = vault(
        "Nothing.",
        "Nothing.",
        &[
            ("plugins/craft/hooks/hooks.json", hooks),
            ("shared/scripts/start.sh", "#!/bin/sh\n"),
        ],
    );
    let script = Path::new("/v/marketplaces/acme/shared/scripts/start.sh");
    vfs.set_executable(script, true).unwrap();
    build(&vfs);
    for packs in [CLAUDE, CODEX] {
        let shipped = Path::new("/v").join(format!("{packs}/craft/scripts/start.sh"));
        assert!(vfs.is_executable(&shipped), "{packs}");
    }
    // Cursor's pack holds no hooks, so nothing there runs the script.
    assert!(!exists(&vfs, &format!("{CURSOR}/craft/scripts")));
}

#[test]
fn a_call_in_a_shared_or_plugin_reference_follows_bare_naming() {
    let vfs = vault(
        "See [[one]].",
        "Nothing.",
        &[
            ("shared/references/one.md", "Run /[[commit]].\n"),
            ("plugins/craft/references/own.md", "Run /[[commit]].\n"),
        ],
    );
    put(
        &vfs,
        "marketplaces/acme/plugins/craft/craft.md",
        "---\nversion: 1.0.0\ncursor: {naming: bare}\n---\n",
    );
    build(&vfs);
    for file in ["one.md", "own.md"] {
        assert_eq!(
            read(&vfs, &format!("{CURSOR}/craft/references/{file}")),
            "Run `/commit`.\n"
        );
    }
}

#[test]
fn shared_holds_only_its_three_folders() {
    let vfs = vault(
        "Nothing.",
        "Nothing.",
        &[
            ("shared/loose.md", "x"),
            ("shared/skills/x/x.md", "x"),
            ("shared/references/skills/fine.md", "x"),
        ],
    );
    let said = refusal(&vfs);
    holds(
        &said,
        &[
            "marketplaces/acme/shared/loose.md (it may hold `references/`, `scripts/` and `assets/`)",
            "marketplaces/acme/shared/skills/",
        ],
    );
    assert!(!said.contains("fine.md"), "{said}");
}

#[test]
fn another_marketplaces_shared_folder_is_out_of_reach() {
    let vfs = vault("![[attribution]]", "Nothing.", &[]);
    put(&vfs, "marketplaces/beta/beta.md", "---\n---\n");
    put(
        &vfs,
        "marketplaces/beta/shared/references/attribution.md",
        RULE,
    );
    holds(&refusal(&vfs), &["link-unresolved", "![[attribution]]"]);
}

#[cfg(unix)]
#[test]
fn a_symlink_may_lead_to_shared_and_not_from_it_into_a_plugin() {
    let tmp = tempfile::tempdir().unwrap();
    let market = tmp.path().join("marketplaces/acme");
    let put = |path: &str, text: &str| {
        let path = tmp.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put("skillwright.md", "---\n---\n");
    put("marketplaces/acme/acme.md", "---\n---\n");
    put(
        "marketplaces/acme/plugins/craft/craft.md",
        "---\nversion: 1.0.0\n---\n",
    );
    put(
        "marketplaces/acme/plugins/craft/references/own.md",
        "Own.\n",
    );
    put("marketplaces/acme/shared/references/all.md", "All.\n");
    let vfs = tradecraft_core::NativeVfs;
    let link = |target: &str, at: &str| {
        std::os::unix::fs::symlink(target, market.join(at)).unwrap();
    };
    link(
        "../../../shared/references/all.md",
        "plugins/craft/references/all.md",
    );
    tradecraft_core::read_layout(&vfs, tmp.path()).unwrap();
    link(
        "../../plugins/craft/references/own.md",
        "shared/references/own.md",
    );
    let err = tradecraft_core::read_layout(&vfs, tmp.path()).unwrap_err();
    holds(
        &err.to_string(),
        &["link-out-of-scope", "shared/references/own.md"],
    );
}
