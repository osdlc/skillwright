/**
 * `license`'s combobox choices: common OSS and Creative Commons SPDX
 * identifiers, plus the two conventions the manifest itself uses —
 * `UNLICENSED` (the default a missing key reads as) and `Unlicense` (SPDX's
 * own public-domain dedication, easy to mistype as the word above it).
 *
 * A licence field shows this list in a dropdown and accepts any other SPDX
 * identifier as free text, so the list is a set of shortcuts, not a
 * validator — nothing here rejects a value that is not on it.
 *
 * @stable
 */
export interface LicenseChoice {
  /** The stored value — an SPDX identifier, or `UNLICENSED`. */
  value: string
  /** A short gloss shown under the identifier. Empty when the identifier
   * alone is clear (`MIT`, `Apache-2.0`). */
  description: string
}

/**
 * The licence shortcuts a licence field offers, in display order: common OSS
 * and Creative Commons SPDX identifiers, then `UNLICENSED`. Not a validator:
 * any other SPDX identifier is a legal value.
 *
 * @stable
 */
export const LICENSE_CHOICES: readonly LicenseChoice[] = [
  { value: 'MIT', description: '' },
  { value: 'Apache-2.0', description: '' },
  { value: 'BSD-2-Clause', description: 'Permissive, two clauses.' },
  { value: 'BSD-3-Clause', description: 'Permissive, adds a no-endorsement clause.' },
  { value: 'ISC', description: 'Permissive, functionally close to MIT.' },
  { value: 'MPL-2.0', description: 'Weak copyleft, applied per file.' },
  { value: 'LGPL-3.0-only', description: 'Weak copyleft, permits linking.' },
  { value: 'GPL-2.0-only', description: 'Copyleft, version 2 only.' },
  { value: 'GPL-3.0-only', description: 'Copyleft, version 3 only.' },
  { value: 'AGPL-3.0-only', description: 'Copyleft, also covers network use.' },
  { value: 'Unlicense', description: 'Public domain dedication.' },
  { value: 'CC0-1.0', description: 'Public domain dedication, Creative Commons.' },
  { value: 'CC-BY-4.0', description: 'Creative Commons, attribution required.' },
  { value: 'CC-BY-SA-4.0', description: 'Creative Commons, attribution and share-alike.' },
  { value: 'UNLICENSED', description: 'Proprietary, not for redistribution.' },
]

/**
 * A typed licence value, trimmed.
 *
 * `null` for nothing, or only whitespace: a form should read that as "nothing
 * typed", never as an empty-string licence.
 *
 * @stable
 */
export function normalizeLicenseInput(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed === '' ? null : trimmed
}
