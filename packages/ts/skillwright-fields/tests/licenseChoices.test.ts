import { describe, it, expect } from 'vitest'
import { LICENSE_CHOICES, normalizeLicenseInput } from '../src/licenseChoices.ts'

describe('LICENSE_CHOICES', () => {
  it('has no duplicate values', () => {
    const values = LICENSE_CHOICES.map((c) => c.value)
    expect(new Set(values).size).toBe(values.length)
  })

  it('values are the SPDX identifiers (or the UNLICENSED convention) — no stray whitespace, no gloss text', () => {
    for (const choice of LICENSE_CHOICES) {
      expect(choice.value).toBe(choice.value.trim())
      expect(choice.value.length).toBeGreaterThan(0)
      expect(choice.value).toMatch(/^[A-Za-z0-9.-]+$/)
    }
  })

  it('includes every identifier the spec names', () => {
    const values = new Set(LICENSE_CHOICES.map((c) => c.value))
    for (const id of [
      'MIT',
      'Apache-2.0',
      'BSD-2-Clause',
      'BSD-3-Clause',
      'ISC',
      'MPL-2.0',
      'LGPL-3.0-only',
      'GPL-2.0-only',
      'GPL-3.0-only',
      'AGPL-3.0-only',
      'Unlicense',
      'CC0-1.0',
      'CC-BY-4.0',
      'CC-BY-SA-4.0',
      'UNLICENSED',
    ]) {
      expect(values.has(id)).toBe(true)
    }
  })

  it('MIT and Apache-2.0 need no gloss', () => {
    expect(LICENSE_CHOICES.find((c) => c.value === 'MIT')?.description).toBe('')
    expect(LICENSE_CHOICES.find((c) => c.value === 'Apache-2.0')?.description).toBe('')
  })

  it('UNLICENSED reads "Proprietary, not for redistribution."', () => {
    expect(LICENSE_CHOICES.find((c) => c.value === 'UNLICENSED')?.description).toBe(
      'Proprietary, not for redistribution.',
    )
  })

  it('Unlicense reads "Public domain dedication."', () => {
    expect(LICENSE_CHOICES.find((c) => c.value === 'Unlicense')?.description).toBe(
      'Public domain dedication.',
    )
  })
})

describe('normalizeLicenseInput', () => {
  it('trims surrounding whitespace', () => {
    expect(normalizeLicenseInput('  MIT  ')).toBe('MIT')
  })

  it('returns null for empty or whitespace-only input', () => {
    expect(normalizeLicenseInput('')).toBeNull()
    expect(normalizeLicenseInput('   ')).toBeNull()
  })

  it('keeps an unrecognised SPDX identifier exactly as typed', () => {
    expect(normalizeLicenseInput('EUPL-1.2')).toBe('EUPL-1.2')
  })

  it('does not fold case — SPDX identifiers are case-meaningful', () => {
    expect(normalizeLicenseInput('mit')).toBe('mit')
  })
})
