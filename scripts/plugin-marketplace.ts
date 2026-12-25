// Prints the `version` of the skillwright plugin, from its vault note.
//
//   node scripts/plugin-marketplace.ts version [--plugin plugin]
//
// The plugin-release workflow compares it with the release tag. osdlc/marketplace copies the built
// packs itself, with its scripts/assemble.mjs.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { parseArgs } from 'node:util'

export const PLUGIN_NAME = 'skillwright'

/** The `version` of the plugin note in the vault. */
export function pluginVersion(pluginDir: string): string {
  const note = readFileSync(
    join(pluginDir, `marketplaces/osdlc/plugins/${PLUGIN_NAME}/${PLUGIN_NAME}.md`),
    'utf8',
  )
  const front = /^---\n([\s\S]*?)\n---/.exec(note)?.[1] ?? ''
  const version = /^version:\s*(\S+)\s*$/m.exec(front)?.[1]
  if (version === undefined) throw new Error('the plugin note has no version')
  return version
}

function main(): void {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { plugin: { type: 'string', default: 'plugin' } },
  })
  if (positionals[0] !== 'version') {
    console.error('usage: plugin-marketplace.ts version [--plugin dir]')
    process.exit(2)
  }
  console.log(pluginVersion(values.plugin))
}

if (process.argv[1] !== undefined && import.meta.filename === process.argv[1]) main()
