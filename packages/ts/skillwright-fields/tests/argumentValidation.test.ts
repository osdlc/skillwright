import { describe, it, expect } from 'vitest'
import {
  isSlug,
  emptyArgument,
  validateArguments,
  issuesForRow,
  deriveArgumentHint,
  type SkillArgument,
} from '../src/argumentValidation.ts'

function arg(overrides: Partial<SkillArgument> = {}): SkillArgument {
  return { ...emptyArgument(), name: 'pr-number', ...overrides }
}

describe('isSlug', () => {
  it('accepts lowercase letters, digits and single hyphens', () => {
    for (const name of ['a', 'pr-number', 'a1', 'a-b-c', 'v2']) {
      expect(isSlug(name)).toBe(true)
    }
  })

  it('rejects everything a slug is not', () => {
    for (const name of ['', 'PR Number', 'pr_number', '-leading', 'trailing-', 'a--b', 'a b']) {
      expect(isSlug(name)).toBe(false)
    }
  })
})

describe('emptyArgument', () => {
  it('is a blank, non-required row', () => {
    expect(emptyArgument()).toEqual({
      name: '',
      description: null,
      required: false,
      values: null,
      default: null,
    })
  })
})

describe('validateArguments', () => {
  it('is empty for an empty list', () => {
    expect(validateArguments([])).toEqual([])
  })

  it('is empty for a well-formed list', () => {
    const issues = validateArguments([
      arg({ name: 'pr-number', required: true }),
      arg({ name: 'format', values: ['markdown', 'json'], default: 'markdown' }),
    ])
    expect(issues).toEqual([])
  })

  it('flags a name that is not a slug', () => {
    const issues = validateArguments([arg({ name: 'PR Number' })])
    expect(issues).toHaveLength(1)
    expect(issues[0]).toMatchObject({ index: 0, field: 'name' })
  })

  it('flags an empty name', () => {
    const issues = validateArguments([arg({ name: '' })])
    expect(issues.some((i) => i.field === 'name')).toBe(true)
  })

  it('flags an empty values list', () => {
    const issues = validateArguments([arg({ values: [] })])
    expect(issues).toHaveLength(1)
    expect(issues[0]).toMatchObject({ index: 0, field: 'values' })
  })

  it('does not flag values as empty when the field is absent (null)', () => {
    const issues = validateArguments([arg({ values: null })])
    expect(issues).toEqual([])
  })

  it('flags a default outside the allowed values', () => {
    const issues = validateArguments([arg({ values: ['a', 'b'], default: 'c' })])
    expect(issues).toHaveLength(1)
    expect(issues[0]).toMatchObject({ index: 0, field: 'default' })
  })

  it('accepts a default that is one of the allowed values', () => {
    const issues = validateArguments([arg({ values: ['a', 'b'], default: 'b' })])
    expect(issues).toEqual([])
  })

  it('does not check a default against values when values is absent', () => {
    const issues = validateArguments([arg({ values: null, default: 'anything' })])
    expect(issues).toEqual([])
  })

  it('flags a duplicate name on the second occurrence, naming the first', () => {
    const issues = validateArguments([arg({ name: 'format' }), arg({ name: 'format' })])
    expect(issues).toHaveLength(1)
    expect(issues[0]).toMatchObject({ index: 1, field: 'name' })
    expect(issues[0]?.message).toContain('argument 1')
  })

  it('reports every issue, not just the first', () => {
    const issues = validateArguments([
      arg({ name: 'PR Number' }),
      arg({ name: 'format', values: [] }),
    ])
    expect(issues.length).toBeGreaterThanOrEqual(2)
  })
})

describe('issuesForRow', () => {
  it('filters to one rows issues', () => {
    const issues = validateArguments([arg({ name: 'bad name' }), arg({ name: 'ok' })])
    expect(issuesForRow(issues, 0)).toHaveLength(1)
    expect(issuesForRow(issues, 1)).toHaveLength(0)
  })
})

describe('deriveArgumentHint', () => {
  it('is null for an empty list', () => {
    expect(deriveArgumentHint([])).toBeNull()
  })

  it('wraps a required argument in angle brackets', () => {
    expect(deriveArgumentHint([arg({ required: true })])).toBe('<pr-number>')
  })

  it('wraps an optional argument in square brackets', () => {
    expect(deriveArgumentHint([arg({ required: false })])).toBe('[pr-number]')
  })

  it('renders an enum pipe-separated inside the bracket', () => {
    const hint = deriveArgumentHint([
      arg({ name: 'mode', required: true, values: ['fast', 'thorough'] }),
    ])
    expect(hint).toBe('<mode: fast|thorough>')
  })

  it('appends the default before the closing bracket', () => {
    const hint = deriveArgumentHint([
      arg({ name: 'format', required: false, values: ['markdown', 'json'], default: 'markdown' }),
    ])
    expect(hint).toBe('[format: markdown|json=markdown]')
  })

  it('joins multiple arguments in declaration order, space separated', () => {
    const hint = deriveArgumentHint([
      arg({ name: 'first', required: true }),
      arg({ name: 'second', required: false }),
    ])
    expect(hint).toBe('<first> [second]')
  })

  it('previews trimmed names and values, dropping blank values, as the writer stores them', () => {
    const padded = arg({ name: 'pr ', required: true, values: ['a ', 'b', '  '], default: 'b' })
    expect(validateArguments([padded])).toEqual([])
    expect(deriveArgumentHint([padded])).toBe('<pr: a|b=b>')
  })

  it('previews a trimmed default and treats a blank default as absent', () => {
    expect(
      deriveArgumentHint([arg({ name: 'pr-number ', required: true, default: ' main ' })]),
    ).toBe('<pr-number=main>')
    expect(deriveArgumentHint([arg({ name: 'x', default: '   ' })])).toBe('[x]')
  })
})
