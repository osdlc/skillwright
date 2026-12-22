import { describe, expect, test } from 'vitest'
import { parseIdentityValue } from '../src/identityValue.ts'

describe('parseIdentityValue', () => {
  test('null for empty input', () => {
    expect(parseIdentityValue('')).toBeNull()
  })

  test('a JSON string is returned unquoted', () => {
    expect(parseIdentityValue('"Ada Lovelace"')).toBe('Ada Lovelace')
  })

  test('an object yields its name', () => {
    expect(parseIdentityValue('{"name":"Ada","email":"a@example.com"}')).toBe('Ada')
  })

  test('an object without a string name is re-serialized', () => {
    expect(parseIdentityValue('{"email":"a@example.com"}')).toBe('{"email":"a@example.com"}')
    expect(parseIdentityValue('{"name":3}')).toBe('{"name":3}')
  })

  test('another JSON value is re-serialized', () => {
    expect(parseIdentityValue('[1, 2]')).toBe('[1,2]')
    expect(parseIdentityValue('null')).toBe('null')
  })

  test('text that is not JSON comes back unchanged', () => {
    expect(parseIdentityValue('Ada Lovelace')).toBe('Ada Lovelace')
  })
})
