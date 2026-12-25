// node --test scripts/plugin-marketplace.test.ts
import { strict as assert } from 'node:assert'
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'

import { pluginVersion } from './plugin-marketplace.ts'

function vault(frontmatter: string): string {
  const plugin = mkdtempSync(join(tmpdir(), 'plugin-marketplace-'))
  const dir = join(plugin, 'marketplaces/osdlc/plugins/skillwright')
  mkdirSync(dir, { recursive: true })
  writeFileSync(join(dir, 'skillwright.md'), `---\n${frontmatter}\n---\nbody\n`)
  return plugin
}

test('pluginVersion reads version from the plugin note', () => {
  assert.equal(pluginVersion(vault('name: skillwright\nversion: 1.2.3')), '1.2.3')
})

test('pluginVersion refuses a note with no version', () => {
  assert.throws(() => pluginVersion(vault('name: skillwright')), /has no version/)
})
