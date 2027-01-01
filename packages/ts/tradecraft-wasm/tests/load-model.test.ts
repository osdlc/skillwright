/**
 * `loadModel` against the document the CLI's own test pins
 * (packages/rust/skillwright/tests/model.rs). Both compare with one committed
 * file, byte for byte, so the package and `skillwright model` give the same
 * document.
 */

import { readFileSync } from 'node:fs'
import { join } from 'node:path'

import { expect, test } from 'vitest'

import { CoreError, loadModel, type SegmentModel } from '../src/core.ts'
import { createNodeVfs } from '../src/node-vfs.ts'

const FIXTURES = join(import.meta.dirname, '../../../rust/skillwright/tests/fixtures')

test('loadModel returns the document `skillwright model` prints', () => {
  const model = loadModel(createNodeVfs(), { vault_root: join(FIXTURES, 'model-vault') })
  expect(`${JSON.stringify(model, null, 2)}\n`).toBe(
    readFileSync(join(FIXTURES, 'golden/model-vault.json'), 'utf-8'),
  )
})

test('the generated types narrow a segment by its type', () => {
  const model = loadModel(createNodeVfs(), {
    vault_root: join(FIXTURES, 'model-vault'),
    harnesses: ['pi'],
  })
  const craft = model.plugins.find((plugin) => plugin.name === 'craft')
  const review = craft?.skills.find((skill) => skill.name === 'review')
  const called = (review?.resolved?.body ?? [])
    .filter((s): s is Extract<SegmentModel, { type: 'call' }> => s.type === 'call')
    .map((s) => `${s.target.plugin}:${s.target.name}`)
  expect(called).toEqual(['craft:lint', 'extra:notes'])
  // Pi carries no commands, so this one is listed and not resolved.
  expect(craft?.commands.map((c) => c.resolved)).toEqual([null])
})

test('loadModel on a vault of two marketplaces needs a name', () => {
  const load = () => loadModel(createNodeVfs(), { vault_root: join(FIXTURES, 'freeform-vault') })
  expect(load).toThrow(CoreError)
  expect(load).toThrow(/ambiguous-marketplace/)
})
