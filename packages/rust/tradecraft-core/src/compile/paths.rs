//! Plain relative paths in a shipped Markdown file that look wrong: one that
//! names a file the pack does not hold there, and one that climbs out of the
//! plugin (spec section 4 rule 26). This is a guess, so each is a warning: a
//! skill may show a path of the reader's own project.

use std::ops::Range;
use std::path::Path;

use markdown_link::code::code_ranges;

use super::render::Renderer;
use super::scan::{
    SCAN, TokenKind, comment_ranges, markdown_link_tokens, plugin_root_tokens, scan_wiki_tokens,
};
use crate::hooks_file::CANONICAL_ROOT;
use crate::layout::SharedDir;

/// What is wrong with a path.
enum Problem {
    /// Its `..` segments climb out of the plugin's folder.
    Outside,
    /// No file ships there.
    Missing,
}

impl Renderer<'_> {
    /// Warns about each plain path in the Markdown file `raw`, read from
    /// `source_path` and landing at `output_path`, that climbs out of the
    /// plugin or names a file that does not ship there. One warning names
    /// every line a path is on. Text a note embeds is not read here: the
    /// embedded file is checked where it ships itself.
    pub(super) fn warn_plain_paths(&mut self, raw: &str, source_path: &Path, output_path: &str) {
        let body = frontmatter_lossless::split(raw).body;
        let body_start = raw.len() - body.len();
        let mut lines_of: Vec<(&str, Vec<usize>)> = Vec::new();
        for (start, path) in plain_paths(body) {
            let line = raw[..body_start + start].matches('\n').count() + 1;
            match lines_of.iter_mut().find(|(seen, _)| *seen == path) {
                Some((_, lines)) if lines.last() == Some(&line) => {}
                Some((_, lines)) => lines.push(line),
                None => lines_of.push((path, vec![line])),
            }
        }
        if lines_of.is_empty() {
            return;
        }
        let shipped = self.shipped_paths(source_path);
        let pack_path = self.pack_path_of(output_path);
        let folder = pack_path.rsplit_once('/').map_or("", |(folder, _)| folder);
        for (path, lines) in lines_of {
            let Some(problem) = self.problem(path, folder, &shipped) else {
                continue;
            };
            let (reason, what) = match problem {
                Problem::Outside => ("path-outside-plugin", "climbs out of the plugin".to_owned()),
                Problem::Missing => {
                    let shared = without_dots(path);
                    let hint = if in_shared_dir(shared) && holds(&shipped, shared) {
                        format!("; for the plugin's shared file, write `{CANONICAL_ROOT}/{shared}`")
                    } else {
                        String::new()
                    };
                    (
                        "path-not-shipped",
                        format!("names no file that ships there{hint}"),
                    )
                }
            };
            let detail = format!(
                "`{path}` on {} {what}. It ships as written (section 4 rule 26)",
                on_lines(&lines)
            );
            self.warn(self.relative_or_verbatim(source_path), reason, detail);
        }
    }

    /// Where every file `source_path` may name lands, in a pack laid out as
    /// Claude Code's: the plugin's own, and the marketplace's `shared/`,
    /// used or not. A file in `shared/` may name only shared ones.
    fn shipped_paths(&self, source_path: &Path) -> Vec<String> {
        let own = !self.in_shared(source_path);
        self.layout
            .files_of(&self.market)
            .filter(|file| {
                file.is_marketplace_shared()
                    || (own && file.plugin.is_some() && file.plugin == self.plugin)
            })
            .filter_map(|file| Self::landing(&file.place))
            .map(|target| target.path)
            .collect()
    }

    /// What is wrong with `path`, written in a file that lands in `folder`. A
    /// skill's reference may write a path from its own folder or from the
    /// skill's.
    fn problem(&self, path: &str, folder: &str, shipped: &[String]) -> Option<Problem> {
        let Some(joined) = join(folder, path) else {
            return Some(Problem::Outside);
        };
        // `../scripts/x` in a skill's reference names one of the skill's files.
        // Higher up it names none of the component's, so it is left alone.
        let in_skill = self
            .skill_base
            .as_deref()
            .and_then(|base| joined.strip_prefix(base)?.strip_prefix('/'))
            .is_some_and(in_shared_dir);
        if !path.starts_with("./") && !in_shared_dir(path) && !in_skill {
            return None;
        }
        let from_skill = self
            .skill_base
            .as_deref()
            .and_then(|base| join(base, path))
            .is_some_and(|joined| holds(shipped, &joined));
        (!from_skill && !holds(shipped, &joined)).then_some(Problem::Missing)
    }
}

/// Whether `shipped` has a file at `path`, or a folder of files there.
fn holds(shipped: &[String], path: &str) -> bool {
    shipped.iter().any(|file| {
        file.strip_prefix(path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// `path` after its leading `./` and `../` segments.
fn without_dots(path: &str) -> &str {
    let mut rest = path;
    while let Some(after) = rest.strip_prefix("./").or_else(|| rest.strip_prefix("../")) {
        rest = after;
    }
    rest
}

/// Whether `path` starts in a `references/`, `scripts/` or `assets/` folder.
fn in_shared_dir(path: &str) -> bool {
    path.split_once('/')
        .is_some_and(|(first, _)| SharedDir::named(first).is_some())
}

/// `path` from `folder`, both `/`-separated, with `.` and `..` resolved.
/// `None` when it climbs above the root `folder` is relative to.
fn join(folder: &str, path: &str) -> Option<String> {
    let mut out: Vec<&str> = Vec::new();
    for segment in folder.split('/').chain(path.split('/')) {
        match segment {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            _ => out.push(segment),
        }
    }
    Some(out.join("/"))
}

/// `line 3`, or `lines 3, 7`.
fn on_lines(lines: &[usize]) -> String {
    let numbers: Vec<String> = lines.iter().map(ToString::to_string).collect();
    let word = if lines.len() == 1 { "line" } else { "lines" };
    format!("{word} {}", numbers.join(", "))
}

/// Each relative path written as text in `body`, code included, that starts
/// with `./`, `references/`, `scripts/` or `assets/`, or has a `..` segment,
/// with its byte offset. A path runs over the characters of rule 16. Left
/// out are a path in a link, an embed, a call or a plugin-root path, which
/// the build reads itself; one in an example of a link in code; one in a URL
/// or an HTML comment; a folder, ending in `/`; and one with a placeholder in
/// or right after it, such as `scripts/<name>.py`.
fn plain_paths(body: &str) -> Vec<(usize, &str)> {
    let is_path = |c: char| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '/');
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(skip) = body[at..].find(is_path) {
        let start = at + skip;
        let run = &body[start..];
        let run = &run[..run.find(|c| !is_path(c)).unwrap_or(run.len())];
        at = start + run.len();
        let path = run.trim_end_matches('.');
        if starts_a_path(&body[..start])
            && !body[at..].starts_with(['<', '{', '$', '[', '%'])
            // `scripts/a*` is a pattern, `**scripts/a**` is emphasis.
            && (body[..start].ends_with('*') || !body[at..].starts_with('*'))
            && looks_relative(path)
            && !in_link_syntax(body, start, at)
        {
            found.push((start, path));
        }
    }
    if found.is_empty() {
        return found;
    }
    let mut unread = spans_the_build_reads(body);
    unread.extend(comment_ranges(body, &code_ranges(body, SCAN.code_rules)));
    found.retain(|(start, _)| !unread.iter().any(|span| span.contains(start)));
    found
}

/// Whether a path may start after `before`: at the start, or after a space,
/// an opening quote or bracket, `=`, `,`, `|` or `*`. Not in a URL, whose
/// query may hold one of those.
fn starts_a_path(before: &str) -> bool {
    let opens = |c: char| c.is_whitespace() || "([\"'`=,|*".contains(c);
    let word = before.rsplit(char::is_whitespace).next().unwrap_or(before);
    before.chars().next_back().is_none_or(opens) && !word.contains("://")
}

/// Whether `start..end` of `body` is written as part of a link: the
/// destination in `[text](path)` or `[label]: path`, or inside the brackets of
/// one of those or of a `[[link]]`. The build reads a live link itself, so
/// this finds the examples in code. `[[ -f path ]]` is a shell test.
fn in_link_syntax(body: &str, start: usize, end: usize) -> bool {
    let before = body[..start].rsplit('\n').next().unwrap_or_default();
    let after = body[end..].split('\n').next().unwrap_or_default();
    if before.ends_with("](") || before.trim_end().ends_with("]:") {
        return true;
    }
    let in_brackets = before
        .rfind('[')
        .is_some_and(|open| !before[open..].contains(']') && !before[open + 1..].starts_with(' '));
    in_brackets
        && after
            .split_once(']')
            .is_some_and(|(_, rest)| rest.starts_with(['(', ':', ']', '[']))
}

/// Whether `path` is one this check reads: a relative path to a file, not a
/// list of folder names such as `scripts/references/assets`.
fn looks_relative(path: &str) -> bool {
    let segments = path.split('/');
    let climbs = segments.clone().any(|segment| segment == "..");
    (path.starts_with("./") || in_shared_dir(path) || climbs)
        && !path.starts_with('/')
        && !path.ends_with('/')
        && !segments.into_iter().any(|segment| segment == "...")
        && !without_dots(path)
            .split('/')
            .all(|segment| SharedDir::named(segment).is_some())
}

/// The spans of `body` the build reads as links, embeds, calls and
/// plugin-root paths, a Markdown link's text included.
fn spans_the_build_reads(body: &str) -> Vec<Range<usize>> {
    scan_wiki_tokens(body, true)
        .into_iter()
        .chain(plugin_root_tokens(body))
        .chain(markdown_link_tokens(body))
        .map(|token| {
            if token.kind == TokenKind::MarkdownLink {
                // The whole link, a slice of `body`.
                let start = token.destination.as_ptr() as usize - body.as_ptr() as usize;
                start..start + token.destination.len()
            } else {
                token.start..token.end
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(body: &str) -> Vec<&str> {
        plain_paths(body)
            .into_iter()
            .map(|(_, path)| path)
            .collect()
    }

    #[test]
    fn a_relative_path_is_read_in_prose_and_code() {
        assert_eq!(
            found(
                "Run `scripts/a.py --x`, then ./b.sh. See (references/c.md), \
                 **assets/d.png** and `--in=../../e/f`.\n\n```sh\npython scripts/g.py\n```\n"
            ),
            [
                "scripts/a.py",
                "./b.sh",
                "references/c.md",
                "assets/d.png",
                "../../e/f",
                "scripts/g.py"
            ]
        );
    }

    #[test]
    fn a_comment_opener_in_code_or_a_shell_test_hides_no_path() {
        assert_eq!(
            found("Open it with `<!--`.\n\nRun scripts/a.py. <!-- scripts/b.py --> ./c.sh"),
            ["scripts/a.py", "./c.sh"]
        );
        assert_eq!(
            found("Type <!-- to open.\n\nRun scripts/a.py."),
            ["scripts/a.py"]
        );
        assert_eq!(found("`if [[ -f scripts/a.py ]]; then`"), ["scripts/a.py"]);
        assert_eq!(found("`[ -f ./a.sh ]` [see ./b.sh]"), ["./a.sh", "./b.sh"]);
    }

    #[test]
    fn what_the_build_reads_itself_is_left_out() {
        for body in [
            "[scripts/a.py](scripts/a.py)",
            "[scripts/a.py](https://x.io/a)",
            "[t]: ../../../a.md",
            "[[../../../a]] ![[scripts/a.py]]",
            "`${PLUGIN_ROOT}/scripts/a.py`",
        ] {
            assert!(found(body).is_empty(), "{body}: {:?}", found(body));
        }
    }

    #[test]
    fn urls_other_paths_patterns_and_folders_are_left_out() {
        for body in [
            "https://x.io/scripts/a.py https://x.io/?f=scripts/a.py",
            "/scripts/a.py ~/scripts/a.py $DIR/scripts/a.py <skill>/scripts/a.py src/scripts/a.py",
            "{root}/../a main..next a...b go test ./... and so on...",
            "scripts/<name>.py scripts/*.py references/{a,b}.md scripts/$X ./${X}",
            "scripts/ ./ ../.. cd ../../../ scripts/.../a.py",
            "the scripts/references/assets folders, and references/assets",
            "<!-- scripts/a.py -->",
            "`[text](references/a.md)` and `[[../../../a]]`",
            "`[t]: scripts/a.py` `[scripts/a.py](https://x.io)` `[scripts/a.py]: b`",
            "`[[note|../../../x]]` `/[[a|see scripts/a.py now]]`",
            "../references/assets",
        ] {
            assert!(found(body).is_empty(), "{body}: {:?}", found(body));
        }
    }

    #[test]
    fn join_resolves_dots_and_stops_at_the_root() {
        assert_eq!(join("skills/a", "./x.md").unwrap(), "skills/a/x.md");
        assert_eq!(join("skills/a", "../../x").unwrap(), "x");
        assert_eq!(join("skills/a", "../../../x"), None);
        assert_eq!(join("", "../x"), None);
    }
}
