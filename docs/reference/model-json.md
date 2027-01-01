# The marketplace model as JSON

`skillwright model` prints one marketplace of a vault as a JSON document:
every plugin, skill and command, with every link and call resolved. A tool
that presents skills, such as a documentation site, reads it instead of
parsing the notes or a built pack.

```sh
skillwright model > model.json                    # the vault's only marketplace
skillwright model --marketplace acme              # one of several
skillwright model --harness claude --harness pi   # for these harnesses only
```

- The command writes no file and does not read `dist/`.
- It runs every rule `build` runs on the vault. A vault that `check` refuses
  is refused here with the same reason and exit code, and stdout stays empty.
  Warnings go to stderr, and are in the document too.
- One document holds one marketplace. In a vault of several, name one with
  `--marketplace`, or the command is refused.

In TypeScript, `loadModel` of
[`@osdlc/tradecraft-wasm`](../../packages/ts/tradecraft-wasm/README.md)
returns the same document, typed. In Rust, call
`tradecraft_core::model::load_marketplace_model`.

## `schema_version`

`schema_version` is 1. It rises when a change can break a reader:

- a field is removed or renamed;
- a field's type or meaning changes;
- a new `type` of segment or `form` of link appears, because a reader that
  skips one loses text.

A new field does not raise it, so ignore fields you do not know. A new harness
does not raise it either: it adds a name to `harnesses`, a key to
`invocations` and a key to `blocks`.

## Two kinds of path

- **`source`** is a file in the vault, relative to the vault's root.
- **`path`** is a file in the built plugin, relative to the plugin's root, as
  Claude Code's pack lays it out. Another harness's pack can name a skill's
  folder differently.

Within a plugin each `path` is unique. A link's `path` is the `path` of the
skill, command or file it reaches, always in the same plugin, so a reader
follows a link by looking its `path` up.

## The document

| Field | Holds |
|---|---|
| `schema_version` | The version of this format |
| `name` | The marketplace's name |
| `description`, `version` | From its note, or `null` |
| `owner` | `{name, email, url}`. The `name` is the marketplace's when its note names no owner. |
| `harnesses` | The harnesses the document was made for: those `--harness` names, else `build.harnesses`, else all |
| `plugins` | Every [plugin](#a-plugin), in name order |
| `uncarried` | The [components](#a-skill-or-command) no pack can hold, which are agents. Their `resolved` is always `null`. |
| `warnings` | What the load noticed: `path`, `reason` and `detail` |

### A plugin

The manifest fields are the ones `build` writes, with what the plugin inherits
from its marketplace and the root file.

| Field | Holds |
|---|---|
| `name`, `display_name` | `display_name` is `null` when not set |
| `version` | `0.1.0` when the note states none |
| `description` | A list of its skills when the note states none |
| `license` | `UNLICENSED` when nothing states one |
| `repository`, `homepage`, `category` | `null` when not set |
| `author` | `{name, email, url}`, or `null` |
| `keywords` | A list, empty when not set |
| `blocks` | Its harness blocks, by harness. A key here replaces the field of that name in that harness's manifest. |
| `source` | Its note |
| `harnesses` | The harnesses, of the document's, whose build carries it |
| `skills`, `commands` | Its [components](#a-skill-or-command), in name order |
| `files` | The [files](#a-file) at its root that belong to no one component: `references/`, `scripts/`, `assets/` and `CHANGELOG.md` |
| `shared` | The files of the marketplace's `shared/` it uses. Each is a [file](#a-file) with its `source`, and the `harnesses` whose pack ships it. |

A plugin's hooks are not in the document.

### A skill or command

| Field | Holds |
|---|---|
| `kind` | `skill`, `command` or `agent` |
| `name`, `description` | As the note gives them |
| `source` | Its note |
| `resolved` | What follows, or `null` |

`resolved` is `null` when the component was not resolved, because no harness in
the document's `harnesses` carries its kind. For example, only some harnesses
take commands. The component is still listed. Otherwise `resolved` holds:

| Field | Holds |
|---|---|
| `path` | `skills/<name>/SKILL.md` or `commands/<name>.md` |
| `invocations` | How each harness that carries it writes a call to it: `{"claude": "/craft:pr-review", "pi": "/skill:craft-pr-review"}` |
| `user_invocable` | `false` when a user cannot call it |
| `disable_model_invocation` | `true` when the model may not call it on its own |
| `argument_hint` | The hint shown for its arguments, or `null` |
| `arguments` | Each argument's `name`, `description`, `required`, `values` and `default` |
| `allowed_tools` | The tools it may use without asking, as the note names them |
| `blocks` | Its harness blocks, by harness, with what it inherits |
| `body` | Its text without frontmatter, as [segments](#segments) |
| `files` | The [files](#a-file) in its folder |

### A file

| Field | Holds |
|---|---|
| `path` | Where it lands in the plugin |
| `executable` | Whether it has the execute bit |
| `body` | For Markdown that `build` compiles, its text with any frontmatter, as [segments](#segments). `null` for any other file, which ships as it is. Its content is not in the document. |

### Segments

A body is a list of segments. In order, they make the whole Markdown text.
Embeds are already expanded.

| `type` | Fields | Is |
|---|---|---|
| `text` | `text` | Markdown, as written. Text such as `<name>` is not escaped for HTML. |
| `link` | `path`, `source`, `label`, `suffix`, `form` | A link to a file of the same plugin |
| `call` | `target`: `plugin`, `name`, `kind` | A call to a skill or command, which can be in another plugin. Its `invocations` say what each harness writes. |
| `literal` | `text` | An embedded file as a fenced block. Nothing in it is a link or a call. |
| `plugin_root` | `path` | The location of a file in the installed plugin, written `${PLUGIN_ROOT}/<path>` in the note. `path` can also be `hooks/hooks.json`. |

A link's `suffix` follows the address, such as `#a-heading`, and is empty for
none. Its `form` says what to write, where `<href>` is the address and the
`suffix`:

| `form` | Write |
|---|---|
| `link` | `[<label>](<href>)`. The `label` is already escaped Markdown. |
| `image` | `![<label>](<href>)` |
| `href` | `<href>` alone. The text around it holds the rest of the link, and `label` is empty. |

The text around a `call` already holds the backticks it is shown in.

## Example

One skill's body, `Run /[[lint]] and follow [[tone]].`:

```json
[
  { "type": "text", "text": "Run `" },
  { "type": "call", "target": { "plugin": "craft", "name": "lint", "kind": "skill" } },
  { "type": "text", "text": "` and follow " },
  {
    "type": "link",
    "path": "references/tone.md",
    "source": "marketplaces/acme/plugins/craft/references/tone.md",
    "label": "tone",
    "suffix": "",
    "form": "link"
  },
  { "type": "text", "text": ".\n" }
]
```

A whole document, with one of everything above, is the test fixture
[model-vault.json](../../packages/rust/skillwright/tests/fixtures/golden/model-vault.json).
