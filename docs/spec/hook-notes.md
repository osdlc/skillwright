# Hook notes, and hooks for Cursor

Status: proposal for [#152](https://github.com/osdlc/skillwright/issues/152).
Not built, not part of [structure v2](structure-v2.md), and not accepted. The
[open questions](#open-questions) are the owner's.

A **hook** is a command that a harness (Claude Code, Codex, Cursor) runs on an
event, such as before it uses a tool. Today a plugin writes all its hooks in one
file, `hooks/hooks.json`, and the build turns that into each harness's file.
This proposal answers the issue's questions about a richer form, and what
hooks in the Cursor pack still need.

## Is it ready to build?

No, for either half.

- **No user.** The [roadmap](roadmap.md) (M7, Q28) says each item needs a named
  user first. On 2026-12-25 no repository in the project (dev, determined,
  osdlc, skills, marketplace, parley, corpora, sitroom, skillwright) has a
  plugin with a `hooks/hooks.json` outside test fixtures.
- **Cursor hooks have one answer and one new problem.** Cursor now documents
  its plugin-root variable for hooks, which was the recorded blocker. But the
  library that renders them writes some matchers that Cursor would never match
  (below).

## Answers to the issue's questions

### Should a hook be its own note?

Yes, when a plugin has enough hooks that one JSON file is hard to follow. JSON
has no comments, so there is nowhere to say why a hook exists. The form
follows the other components. This is
`plugins/tools/hooks/guard-push/guard-push.md`:

```markdown
---
event: PreToolUse
matcher: Bash
command: ${PLUGIN_ROOT}/hooks/guard-push/scripts/guard.sh
timeout: 5
---

Stops a push to `main`. Added after two pushes by mistake in October.
```

1. The frontmatter keys are the ones `hooks.json` has today: `event`,
   `matcher`, `command`, `timeout` and the rest, with the same checks. `event`
   is required. One note is one hook.
2. The body is documentation. It ships in no pack.
3. A plugin has `hooks/hooks.json` or hook notes. Both is an error, so there is
   one place to look. `hooks.json` keeps working unchanged.
4. Notes are read in folder-name order, so the output is stable. The order
   carries no meaning.

This breaks no v2 vault: today a folder under `hooks/` is refused.

### How does one source map to each harness?

It already does. A `hooks.json` entry becomes an `agent_adapt::Hook`, and
`agent-adapt` renders that for each harness. A note would become the same
`Hook`, so nothing after the parser changes. Events keep Claude Code's names in
source.

| | Claude Code | Codex | Cursor |
|---|---|---|---|
| File shape | grouped by event, then matcher | the same | `{"version": 1, "hooks": …}`, flat for each event |
| Event names | `PreToolUse` | `PreToolUse` | `preToolUse` |
| `${PLUGIN_ROOT}` becomes | `${CLAUDE_PLUGIN_ROOT}` | `${PLUGIN_ROOT}` | `${CURSOR_PLUGIN_ROOT}` |

### How are harness differences expressed?

- **An event a harness lacks:** the hook is left out of that pack with a
  `hook-left-out` warning, as today. With agent-adapt 0.19.7, nine events reach
  all three harnesses: `SessionStart`, `SessionEnd`, `UserPromptSubmit`,
  `PreToolUse`, `PostToolUse`, `SubagentStart`, `SubagentStop`, `Stop` and
  `PreCompact`.
- **Matchers:** `agent-adapt` translates tool names for tool events. `Bash`
  becomes `Shell` for Cursor.
- **Anything else:** a harness block, as every other note has
  ([D-HJCZ](../decisions/D-HJCZ-harness-blocks.md)). Its keys replace the
  hook's own for that harness:

  ```yaml
  event: PreToolUse
  matcher: Edit|Write
  cursor:
    matcher: Write
  ```

What this cannot hide: each harness sends a hook its own JSON on stdin and
reads its own JSON back. A script that reads one harness's fields does not work
on another because the event name was translated. A script can tell where it is
from `{{harness}}`, passed as an argument.

### Is Cursor's hook variable verified?

By documentation, yes. By a run, no.

- Cursor's Hooks page lists `CURSOR_PLUGIN_ROOT`, "Install directory of the
  plugin that provides the hook", set "For plugin hooks". harness-reference
  recorded it on 2026-11-14 (`Cursor Session environment`), after v2 was
  written. Read again on 2026-12-25 at <https://cursor.com/docs/hooks>, which
  now redirects to `docs.grok.com/build/agents-window/hooks`.
- That page also says a plugin's hooks run from the plugin's install folder,
  except `stop` and `subagentStop`, which run from the workspace root. So a
  command keeps the variable, and never relies on the working directory.
- Codex's hook variable rests on the same kind of evidence, and its pack ships
  hooks.

### Can a script live in the hook's folder?

Yes, in `hooks/<h>/scripts/`, shipped at the same path in the pack. A command
names it in full, `${PLUGIN_ROOT}/hooks/<h>/scripts/guard.sh`. No new path
syntax is needed, and the build already refuses a path that the pack does not
ship. A script that two hooks use stays in the plugin's `scripts/`.

## What hooks in the Cursor pack still need

This part does not depend on hook notes and could ship first.

1. **Matchers in `agent-adapt`.** Rendering a `PreToolUse` hook for Cursor with
   agent-adapt 0.19.7 gives:

   | Source matcher | Written for Cursor | Cursor's tool types |
   |---|---|---|
   | `Bash` | `Shell` | `Shell` |
   | `Edit\|Write` | `Edit\|Write` | `Write`; there is no `Edit` |
   | `mcp__x__y` | `mcp__x__y` | `MCP:<tool_name>` |

   A hook on `Edit` alone, or on an MCP tool, would build with no warning and
   never run. A guard that silently never runs is worse than one that is left
   out. The fix belongs in `agent-adapt`: translate these, or refuse them so
   that `hook-left-out` names them.
2. **skillwright:** set the variable and `carries_hooks` in the Cursor profile,
   drop the `cursor-hooks-left-out` warning, change section 4 rule 23, and add
   a Cursor file to the hook fixtures.
3. **One run in Cursor**, with a plugin whose hook writes `$CURSOR_PLUGIN_ROOT`
   to a file. It needs a signed-in Cursor, so it was not done here.

## Open questions

- **Q1. Build hook notes now, or wait?** Recommendation: wait for the first
  plugin that has more than a couple of hooks.
- **Q2. Is Cursor's documentation enough, or is a run required?** The spec and
  the roadmap ask for a probe. Recommendation: accept the documentation, as for
  Codex, once the matcher problem is fixed, and do the run when a real plugin
  has a hook.
- **Q3. How does a hook say it is for one harness only?** `targets` was removed
  on purpose. Recommendation: no key at first. An event only one harness has
  already does it, and a command can check `{{harness}}`.
- **Q4. What happens to `hooks.json` once notes exist?** Recommendation: keep
  both forms, never in the same plugin. A hooks file copied from Claude Code's
  documentation should keep working.

## Acceptance criteria, when it is built

Cursor hooks:

- [ ] A Cursor pack holds its hooks file, matching a fixture, with
      `${CURSOR_PLUGIN_ROOT}` and Cursor's event names.
- [ ] A matcher that Cursor cannot match is translated or reported, never
      written as it is.
- [ ] A hook event that Cursor lacks is reported as `hook-left-out`.

Hook notes:

- [ ] A plugin's `hooks.json` and the same hooks as notes build byte-identical
      packs for every harness, scripts aside.
- [ ] A plugin with both forms is refused, naming both.
- [ ] A script in `hooks/<h>/scripts/` ships, and a command naming a missing one
      is refused.
- [ ] A harness block changes only that harness's pack.
- [ ] A note's body is in no pack.
