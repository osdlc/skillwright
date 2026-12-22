/**
 * The two Agent Skills facts a form needs between keystrokes: what a typed
 * name will be slugged to, and how much room `description` has left. Whether
 * a value is admissible is the backend's answer, not this module's; see
 * "Derivation, not judgement" in `../README.md`.
 */

/** Maximum length of a component `description`, per the Agent Skills spec —
 * the `maxlength` and the counter under the field. The refusal for exceeding
 * it is the backend's, under `description_too_long`.
 *
 * @experimental
 */
export const DESCRIPTION_MAX_LEN = 1024

/**
 * Kebab-slug arbitrary text the same way `tradecraft_core::discover::slugify`
 * does: lowercase every ASCII letter, replace every character that is not an
 * ASCII letter or digit — a hyphen included — with a hyphen, collapse
 * consecutive hyphens, and trim a leading or trailing one. Never truncates:
 * the length cap is the backend's to enforce, not this preview's to hide.
 *
 * `''` for text with no ASCII letter or digit: that text has no legal slug,
 * and the caller shows no preview rather than a made-up one.
 *
 * @stable
 */
export function slugifyName(input: string): string {
  let mapped = ''
  for (const c of input) {
    mapped += /[a-zA-Z0-9]/.test(c) ? c.toLowerCase() : '-'
  }
  return mapped.replace(/-{2,}/g, '-').replace(/^-+|-+$/g, '')
}
