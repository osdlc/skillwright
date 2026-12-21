import { describe, expect, test } from 'vitest'
import { normalizeKeywords } from '../src/keywords.ts'

describe('normalizeKeywords', () => {
  test('trims whitespace around each tag', () => {
    expect(normalizeKeywords([' cli ', 'git '])).toEqual(['cli', 'git'])
  })

  test('drops empty and whitespace-only entries', () => {
    expect(normalizeKeywords(['cli', '', '   ', 'git'])).toEqual(['cli', 'git'])
  })

  test('keeps input order', () => {
    expect(normalizeKeywords(['zeta', 'alpha', 'mu'])).toEqual(['zeta', 'alpha', 'mu'])
  })

  test('drops a case-insensitive duplicate, keeping the first spelling', () => {
    expect(normalizeKeywords(['Bug', 'bug', 'BUG'])).toEqual(['Bug'])
  })

  test('an empty list stays empty', () => {
    expect(normalizeKeywords([])).toEqual([])
  })
})
