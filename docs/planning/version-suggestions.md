# Version suggestions: which level, and why

Status: proposal, not scheduled.

## Goal

A plugin author should not have to work out by hand which part of a plugin's version to raise.
skillwright should read what changed since the last release, and propose the next version with its
reasons.

## Today

`bump --changed-since <ref|dir>` finds the plugins that changed since a baseline and bumps them.
The author still picks the level (`--major`, `--minor` or `--patch`, the default), one level for the
whole run, and the report does not say what changed.

## Proposal

The level comes from the kind of change. The highest wins.

| Change since the baseline | Level |
|---|---|
| A skill, agent, command or hook removed or renamed | major |
| An argument removed, renamed or made required | major |
| A skill, agent, command or hook added | minor |
| An optional argument added | minor |
| A body, reference, script or other shipped file edited | patch |
| Only the plugin's manifest changed | none (`manifest-only`, as today) |
| The version already moved by at least this level | none (`version-moved`) |

- The text report prints, for each plugin, the current version, the suggested version and the level,
  then one line per reason with the files behind it.
- `--json` adds `baseline_version`, `suggested_version`, `level` and `reasons`, a list of
  `{kind, files}`.
- The rule is a pure function in `tradecraft-core` over two sets of members. The CLI builds the
  baseline set, as `--changed-since` does now.

`version-moved` needs one change. Today any move since the baseline counts. A patch bump on a plugin
that then lost a skill should still be reported.

## Open questions

- **Which form?** Options: `bump --changed-since <ref> --suggest`, or a new level such as `--auto`
  that writes the suggested version. Recommendation: `--auto`, with `--dry-run` as the way to only
  look, because it adds one flag and no verb.
- **Before 1.0**, does a breaking change raise the minor part, as Cargo does? The table assumes it
  does not.
- **What about `build.bump.patch: timestamp`?** A minor or major suggestion must still win over it.

## Acceptance criteria

- [ ] A skill added gives minor, and the reason names its file.
- [ ] A skill removed or renamed gives major.
- [ ] A required argument added gives major. An optional one gives minor.
- [ ] Only a skill's body edited gives patch.
- [ ] Only the plugin's manifest changed gives no suggestion.
- [ ] A version already raised by at least the suggested level gives no suggestion. One raised by
      less does.
- [ ] A git ref and a built directory with the same content give the same answer.
- [ ] Writing the suggestion changes only the version in the plugin note.
- [ ] The CLI README describes the option.

## Out of scope

A written summary of the changes for a changelog. It could be a later step on top of the reasons.
