# Hook translation: how far to go

Status: proposed, not accepted. The harness facts were read on 2026-10-05 unless a line says
otherwise. Check them again before building on them.

This is about the data a hook reads and writes when it runs. The form hooks are written in is
[#152](https://github.com/osdlc/skillwright/issues/152)'s question.

## Summary

- Each harness (Claude Code, Codex, Cursor) sends its own JSON to a hook, and expects its own JSON
  back. skillwright translates only what is known at build time.
- Proposal: a run-time adapter normalises the envelope and a short, documented list of events.
  Everything else reaches the script as the harness sent it.
- Main rule: translate a field only when there is a source for every harness. Never guess.

## Context

Hook data crosses six surfaces:

| Surface | When | Today |
|---|---|---|
| File shape, event names, plugin-root variable | build | translated |
| Tool names in a matcher | build | translated with the table for permission names, which is wrong for Codex ([below](#a-bug-to-fix-now)) |
| Fields a harness cannot hold | build | the hook is left out, with a warning |
| Envelope: harness, event, session id, cwd, transcript | run | normalised by `@osdlc/observe/hook` |
| Event body: tool name, tool input, prompt text | run | not translated |
| Reply: allow, deny, ask, continue, context, exit code | run | not translated |

The build translates for Claude Code and Codex. The Cursor pack gets no hooks yet, with a warning.

The build-time surfaces are rendered by
[`agent-adapt`](https://github.com/osdlc/osdlc/tree/main/packages/rust/agent-adapt). The envelope's
rules are in observe's
[D-10](https://github.com/osdlc/osdlc/blob/main/packages/ts/observe/docs/planning/decisions/D-10-hook-envelope.md),
which stays experimental until the question here is decided.

## Options

- **A. Envelope only.** Little upkeep, and nothing is silently wrong. But every script branches per
  harness to read even a shell command.
- **B. Envelope and a short list of events (proposed).** Covers the hooks people write most: stop
  checks, prompt checks, and guards on shell and file tools. Each addition needs a source for every
  harness.
- **C. Everything.** The easiest for authors, but a draft of it left 22 fields with no source.

With B, the adapter fully normalises:

- `Stop`, `UserPromptSubmit`, `SessionStart` and `SessionEnd`;
- `PreToolUse` and `PostToolUse` for `Bash`, `Read`, `Edit` and `Write`.

Every other event body stays in `raw`, marked for example `normalized: false`. The list grows only
when every harness's fields for the new event have a source.

## Rules, whichever option is chosen

1. **Source every translation.** Otherwise pass the field through and report the gap.
2. **Rate each event mapping** `exact`, `approximate` or `none`. Cursor's `beforeSubmitPrompt` maps
   to `UserPromptSubmit`, but its timing and blocking may differ.
3. **Keep hook tool names in their own table**, apart from permission names.
4. **Keep the reply small:** allow, deny or ask on tool events; block or continue on `Stop`; extra
   context. The rest goes through per harness.
5. **Version the canonical schema.**
6. **Use Claude Code's spelling** as the canonical one. The build already does, and Codex mostly
   mirrors it.

## A bug to fix now

This needs no adapter. In `agent-adapt`, `ToolRegistry` maps `Bash` to `shell` for Codex, which is
Codex's permission name. The hook renderer translates matchers through the same table. Codex's
hooks page says a hook's `tool_name` is `Bash` for shell commands and `apply_patch` for file edits,
and the matcher runs against that. So a `PreToolUse` hook that matches `Bash` is written for Codex
with the matcher `shell`, and probably never runs. The code still did this on 2026-12-28.

The same table turns `Edit|Write` into `edit_file|write_file` and `Read` into `read_file`. The
edit names probably never match either, since Codex names a file edit `apply_patch`. What Codex
calls a file read in a hook is not known.

- [ ] Confirm it in a real Codex session, for `Bash` and for `Edit|Write`. Find out what Codex
      accepts as a matcher for edits and reads.
- [ ] Give hook matchers their own tool-name table in `agent-adapt`, with a source for each name.
- [ ] Test the matchers rendered for Codex: `Bash` stays `Bash`, and `Edit`, `Write` and `Read`
      become what the session showed.

Cursor has the same kind of gap. Its hook tool types include `Shell`, `Read` and `Write`, and no
`Edit` is listed there.

## What the harnesses send and expect

From [Claude Code](https://code.claude.com/docs/en/hooks), [Codex](https://learn.chatgpt.com/docs/hooks)
and [Cursor](https://cursor.com/docs/hooks). "None" means the page documents nothing.

### Input

| Meaning | Claude Code | Codex | Cursor |
|---|---|---|---|
| Event | `hook_event_name` | `hook_event_name` | `hook_event_name`, in camelCase |
| Session | `session_id` | `session_id` | `conversation_id` |
| Turn or prompt | `prompt_id` | `turn_id` | `generation_id` (that it equals a turn is unverified) |
| Working directory | `cwd` | `cwd` | `cwd` on tool events; not on `stop` |
| Transcript | `transcript_path` | `transcript_path`, may be null | `transcript_path`, may be null |
| Model | on `SessionStart` only, not always | `model` | `model` |
| Permission mode | `permission_mode` | `permission_mode` | none |
| Tool | `tool_name`: `Bash` | `tool_name`: `Bash`, `apply_patch` | `tool_name`: `Shell`, `Read`, `Write` |
| Shell command | `tool_input.command` | `tool_input.command` | `tool_input.command` |
| Already continued | `stop_hook_active` | `stop_hook_active` | `loop_count` above 0 |
| Last message, on stop | `last_assistant_message` | `last_assistant_message`, may be null | none |

### Reply

| Meaning | Claude Code | Codex | Cursor |
|---|---|---|---|
| Keep working, on stop | `decision: "block"` and `reason` | the same | `followup_message` |
| Decide a tool call | `hookSpecificOutput.permissionDecision` | the same | `permission`; `ask` is accepted but not enforced on `preToolUse` |
| Give the reason for a tool decision | `hookSpecificOutput.permissionDecisionReason` | the same, or exit 2 with the reason on stderr | `agent_message` to the agent, `user_message` to the user, both when denied |
| Change the tool's input | `hookSpecificOutput.updatedInput` | the same, with allow only | `updated_input` |
| Add context, before a tool | `hookSpecificOutput.additionalContext` | the same | none |
| Message to the user | `systemMessage` | `systemMessage` | `user_message` on `preToolUse`, when denied; none on `stop` |
| Halt the agent | `continue: false` and `stopReason` | the same | none |
| Block by exit code | 2 | 2 | 2 |

A hook's `timeout` is in seconds in all three files.

## Open questions

- **Order.** Claude Code and Codex start all matching hooks at once, so an order in the source does
  not hold. If order matters, the build could write one entry per event and matcher, and the adapter
  could run the scripts in turn and merge the replies: deny beats ask, ask beats allow. One slow
  script then delays the rest, and they share one timeout.
- **The name of "keep working".** A canonical `continue: true` would clash with the real `continue`
  field, where `false` halts the agent. Use another name.
- **Exit codes.** Exit 2 blocks in all three harnesses, and it is also a common code for a usage
  error. The adapter must never exit 2 for its own errors when a harness runs it. Proposal: exit 1
  and print `{}`.
- **Failing closed.** Cursor has `failClosed`. Claude Code and Codex have no such key. Should the
  adapter offer it there, by blocking when a guard crashes?
- **Where the adapter lives.** `@osdlc/observe` already reads the envelope. `agent-adapt` holds the
  names a mapping would be built from.

## If option B is accepted

- `agent-adapt` gains sourced claims for payload fields, reply paths and hook tool names, and each
  event mapping carries its rating.
- The build report shows the rating.
- The build writes the mapping that the adapter reads, so harness spellings live in one place.
