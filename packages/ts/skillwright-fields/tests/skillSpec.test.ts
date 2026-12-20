import { describe, expect, test } from 'vitest'
import { DESCRIPTION_MAX_LEN, slugifyName } from '../src/skillSpec.ts'

describe('slugifyName', () => {
  test('lowercases, replaces punctuation and spaces, and trims edge hyphens', () => {
    expect(slugifyName('My Skill!')).toBe('my-skill')
    expect(slugifyName('changelog helper')).toBe('changelog-helper')
  })

  test('collapses doubled hyphens and trims a leading or trailing one', () => {
    expect(slugifyName('no--doubles')).toBe('no-doubles')
    expect(slugifyName('-lead')).toBe('lead')
    expect(slugifyName('trail-')).toBe('trail')
  })

  test('never truncates: the length cap is the backend’s to refuse', () => {
    const long = 'a'.repeat(70)
    expect(slugifyName(long)).toBe(long)
  })

  test('an already-legal slug is echoed back unchanged', () => {
    expect(slugifyName('changelog-helper')).toBe('changelog-helper')
  })

  test('text with no ASCII letter or digit has no slug to preview', () => {
    expect(slugifyName('!!!')).toBe('')
    expect(slugifyName('   ')).toBe('')
    expect(slugifyName('日本語')).toBe('')
  })
})

test('the description cap matches the 1024 discover.rs enforces', () => {
  expect(DESCRIPTION_MAX_LEN).toBe(1024)
})
