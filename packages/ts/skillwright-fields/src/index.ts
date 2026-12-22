/**
 * Editor-side field derivations for skillwright skill notes: the pure rules an
 * editor needs before a note exists. Most exports mirror `tradecraft-core`;
 * `deriveArgumentHint` mirrors `agent-adapt`.
 *
 * Derivation only: whether a value is admissible is the backend's answer, not
 * this package's. `../README.md` gives the reasoning ("Derivation, not
 * judgement") and why nothing here imports an app's generated types ("No host
 * types").
 *
 * Pure: no framework, no DOM, no dependencies.
 */

export {
  deriveArgumentHint,
  emptyArgument,
  isSlug,
  issuesForRow,
  validateArguments,
  type ArgumentIssue,
  type SkillArgument,
} from './argumentValidation.ts'
export { parseIdentityValue } from './identityValue.ts'
export { normalizeKeywords } from './keywords.ts'
export { LICENSE_CHOICES, normalizeLicenseInput, type LicenseChoice } from './licenseChoices.ts'
export { DESCRIPTION_MAX_LEN, slugifyName } from './skillSpec.ts'
