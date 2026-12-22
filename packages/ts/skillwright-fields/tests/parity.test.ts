// The same vectors the Rust side reads: tradecraft-core (slug, arguments
// rules) and agent-adapt's hint renderer, in
// packages/rust/tradecraft-core/tests/fixtures/field-parity.json.
import { readFileSync } from 'node:fs'

import { describe, expect, test } from 'vitest'
import {
  deriveArgumentHint,
  slugifyName,
  validateArguments,
  type SkillArgument,
} from '../src/index.ts'

interface Fixture {
  slugify: { input: string; expected: string }[]
  arguments: { case: string; arguments: Partial<SkillArgument>[]; valid: boolean }[]
  hint: { case: string; arguments: Partial<SkillArgument>[]; expected: string | null }[]
}

const fixture: Fixture = JSON.parse(
  readFileSync(
    new URL('../../../rust/tradecraft-core/tests/fixtures/field-parity.json', import.meta.url),
    'utf8',
  ),
)

// The fixture omits null keys, as a note's frontmatter does.
const full = (rows: Partial<SkillArgument>[]): SkillArgument[] =>
  rows.map((row) => ({
    name: '',
    description: null,
    required: false,
    values: null,
    default: null,
    ...row,
  }))

describe('shared parity vectors', () => {
  test('the fixture is not empty', () => {
    expect(fixture.slugify.length).toBeGreaterThan(0)
    expect(fixture.arguments.length).toBeGreaterThan(0)
    expect(fixture.hint.length).toBeGreaterThan(0)
  })

  test.each(fixture.slugify)('slugifyName($input)', ({ input, expected }) => {
    expect(slugifyName(input)).toBe(expected)
  })

  test.each(fixture.arguments)('validateArguments: $case', (c) => {
    expect(validateArguments(full(c.arguments)).length === 0).toBe(c.valid)
  })

  test.each(fixture.hint)('deriveArgumentHint: $case', (c) => {
    expect(deriveArgumentHint(full(c.arguments))).toBe(c.expected)
  })
})
