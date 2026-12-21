// One runnable example per public item, through the package name, the way a
// consumer imports it. The README "Use" block is checked against
// readme-snippet.ts, so what the README shows is what runs.
import { readFileSync } from 'node:fs'

import { expect, test } from 'vitest'
import {
  DESCRIPTION_MAX_LEN,
  LICENSE_CHOICES,
  deriveArgumentHint,
  emptyArgument,
  isSlug,
  issuesForRow,
  normalizeKeywords,
  normalizeLicenseInput,
  parseIdentityValue,
  slugifyName,
  validateArguments,
  type ArgumentIssue,
  type LicenseChoice,
  type SkillArgument,
} from '@osdlc/skillwright-fields'

const row = (over: Partial<SkillArgument>): SkillArgument => ({ ...emptyArgument(), ...over })

test('slugifyName', () => {
  expect(slugifyName('My Skill!')).toBe('my-skill')
})

test('DESCRIPTION_MAX_LEN', () => {
  expect(DESCRIPTION_MAX_LEN).toBe(1024)
})

test('validateArguments and ArgumentIssue', () => {
  const issues: ArgumentIssue[] = validateArguments([row({ name: 'Bad Name' })])
  expect(issues).toHaveLength(1)
  expect(issues[0]).toMatchObject({ index: 0, field: 'name' })
})

test('issuesForRow', () => {
  const issues = validateArguments([row({ name: 'ok' }), row({ name: 'Bad' })])
  expect(issuesForRow(issues, 0)).toEqual([])
  expect(issuesForRow(issues, 1)).toHaveLength(1)
})

test('deriveArgumentHint', () => {
  expect(deriveArgumentHint([row({ name: 'pr', required: true })])).toBe('<pr>')
  expect(deriveArgumentHint([])).toBeNull()
})

test('emptyArgument', () => {
  expect(emptyArgument()).toEqual({
    name: '',
    description: null,
    required: false,
    values: null,
    default: null,
  })
})

test('isSlug', () => {
  expect(isSlug('pr-number')).toBe(true)
  expect(isSlug('PR Number')).toBe(false)
})

test('normalizeKeywords', () => {
  expect(normalizeKeywords([' Bug ', 'bug', '', 'docs'])).toEqual(['Bug', 'docs'])
})

test('LICENSE_CHOICES and LicenseChoice', () => {
  const mit: LicenseChoice | undefined = LICENSE_CHOICES.find((c) => c.value === 'MIT')
  expect(mit).toEqual({ value: 'MIT', description: '' })
})

test('normalizeLicenseInput', () => {
  expect(normalizeLicenseInput('  MIT ')).toBe('MIT')
  expect(normalizeLicenseInput('   ')).toBeNull()
})

test('parseIdentityValue', () => {
  expect(parseIdentityValue('"Ada"')).toBe('Ada')
  expect(parseIdentityValue('{"name":"Ada","email":"a@example.com"}')).toBe('Ada')
})

test('the README "Use" block is the readme-snippet.ts example', () => {
  const readme = readFileSync(new URL('../README.md', import.meta.url), 'utf8')
  const snippet = readFileSync(new URL('./readme-snippet.ts', import.meta.url), 'utf8')
  const block = /## Use\n\n```ts\n([\s\S]*?)```/.exec(readme)?.[1]
  expect(block).toBe(snippet)
})
