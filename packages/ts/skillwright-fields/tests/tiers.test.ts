import { readFileSync } from 'node:fs'

import { expect, test } from 'vitest'
import * as pkg from '../src/index.ts'

const tierOf = (name: string): string | undefined => {
  for (const file of [
    'argumentValidation',
    'identityValue',
    'keywords',
    'licenseChoices',
    'skillSpec',
  ]) {
    const source = readFileSync(new URL(`../src/${file}.ts`, import.meta.url), 'utf8')
    const at = source.search(new RegExp(`export (?:function|const|interface) ${name}\\b`))
    if (at < 0) continue
    const doc = source.slice(0, at).split('/**').pop() ?? ''
    return /@(stable|experimental)\b/.exec(doc)?.[1]
  }
}

test('every exported value carries a tier tag, and the experimental set is exactly this', () => {
  const experimental = Object.keys(pkg)
    .filter((name) => tierOf(name) === 'experimental')
    .sort()
  expect(Object.keys(pkg).filter((name) => tierOf(name) === undefined)).toEqual([])
  expect(experimental).toEqual(['DESCRIPTION_MAX_LEN', 'isSlug'])
})
