/**
 * Validation and derivation for `arguments`, mirroring
 * `tradecraft_core::frontmatter::validate_arguments` and
 * `agent_adapt::render::derive_argument_hint` rule for rule and byte for
 * byte. The core is the authority — a write that slips past this still gets
 * refused there, under `invalid-arguments` — but an editor that only found
 * out at save time would be a worse editor, so the same four rules run here
 * first.
 */

/**
 * One `arguments` entry: the peer of `agent_adapt::model::Argument`.
 *
 * Declared here rather than imported from an app's generated wire types —
 * the shape is the Rust model's, and a structurally identical generated type
 * is assignable to it without this package depending on the app that
 * generated it.
 *
 * @stable
 */
export interface SkillArgument {
  name: string
  description: string | null
  /** Absent and `false` mean the same thing; the writer collapses both. */
  required: boolean
  /** `null` for no enum. An empty list is a refusal, not "no enum". */
  values: string[] | null
  default: string | null
}

/** `^[a-z0-9]+(-[a-z0-9]+)*$` — the Agent Skills spec's `name` language. */
const SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/

/**
 * Whether `name` is a slug: the Agent Skills spec's `name` language.
 *
 * @experimental
 */
export function isSlug(name: string): boolean {
  return SLUG.test(name)
}

/**
 * A fresh row for an "Add argument" button — every field at its empty default.
 *
 * @stable
 */
export function emptyArgument(): SkillArgument {
  return { name: '', description: null, required: false, values: null, default: null }
}

/**
 * Which row and field one validation failure is about, plus the message.
 *
 * @stable
 */
export interface ArgumentIssue {
  index: number
  field: 'name' | 'values' | 'default'
  message: string
}

/**
 * Every rule violation in `args`, checked per row in declaration order and
 * then once more across the whole list for duplicate names — the same four
 * rules the core enforces:
 *
 * 1. `name` is a slug.
 * 2. `values`, when present, is not empty.
 * 3. `default`, when present alongside `values`, is one of `values`.
 * 4. `name` is unique across the list.
 *
 * Returns every issue found, not just the first — an editor wants to mark
 * every bad row at once, not make the author fix them one at a time.
 *
 * @stable
 */
export function validateArguments(args: SkillArgument[]): ArgumentIssue[] {
  const issues: ArgumentIssue[] = []
  const firstSeenAt = new Map<string, number>()

  args.forEach((arg, index) => {
    const name = arg.name.trim()
    if (!isSlug(name)) {
      issues.push({
        index,
        field: 'name',
        message: name
          ? `"${name}" is not a slug — use lowercase letters, digits and hyphens, e.g. "pr-number".`
          : 'Name is required.',
      })
    }

    if (arg.values !== null && arg.values.length === 0) {
      issues.push({
        index,
        field: 'values',
        message: 'Remove the allowed values for no enum, or list at least one.',
      })
    }

    if (arg.values !== null && arg.values.length > 0 && arg.default !== null) {
      if (!arg.values.includes(arg.default)) {
        issues.push({
          index,
          field: 'default',
          message: `Default "${arg.default}" must be one of the allowed values.`,
        })
      }
    }

    if (name) {
      const firstIndex = firstSeenAt.get(name)
      if (firstIndex === undefined) {
        firstSeenAt.set(name, index)
      } else {
        issues.push({
          index,
          field: 'name',
          message: `"${name}" is already used by argument ${firstIndex + 1}.`,
        })
      }
    }
  })

  return issues
}

/**
 * The issues about one row, for an editor rendering per-row inline errors.
 *
 * @stable
 */
export function issuesForRow(issues: ArgumentIssue[], index: number): ArgumentIssue[] {
  return issues.filter((issue) => issue.index === index)
}

/**
 * Folds `args` into a single `argument-hint` string, in declaration order —
 * byte-identical to `agent_adapt::render::derive_argument_hint` over the
 * arguments as the writer stores them: name, values and default trimmed,
 * blank values dropped, a blank default absent. `null` for an empty list.
 * Used only to preview what publish would derive; the actual derivation
 * happens in the core, at publish time, and is never written back into the
 * note.
 *
 * | Shape | Token |
 * |---|---|
 * | required | `<name>` |
 * | optional | `[name]` |
 * | with an enum | `<name: a\|b>` / `[name: a\|b]` |
 * | with a default | `=default` appended before the closing bracket |
 *
 * @stable
 */
export function deriveArgumentHint(args: SkillArgument[]): string | null {
  if (args.length === 0) return null
  return args.map(hintToken).join(' ')
}

function hintToken(arg: SkillArgument): string {
  const open = arg.required ? '<' : '['
  const close = arg.required ? '>' : ']'
  let body = arg.name.trim()
  const values = (arg.values ?? []).map((v) => v.trim()).filter((v) => v !== '')
  if (values.length > 0) {
    body = `${body}: ${values.join('|')}`
  }
  const fallback = arg.default?.trim()
  if (fallback) {
    body = `${body}=${fallback}`
  }
  return `${open}${body}${close}`
}
