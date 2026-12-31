import { existsSync } from 'node:fs'
import { dirname, relative, resolve } from 'node:path'
import type { Plugin } from 'vite'

const source = resolve(import.meta.dirname, 'src')
const overlay = resolve(source, 'fork/overlay')

/**
 * Replaces an upstream module `src/<path>` with `src/fork/overlay/<path>` when that file
 * exists. The overlay file itself still receives the upstream original, so it can extend it.
 */
export function forkOverlay(): Plugin {
  return {
    name: 'fork-overlay',
    enforce: 'pre',
    async resolveId(id, importer, options) {
      if (!importer || !id.startsWith('.')) return null
      const original = await this.resolve(id, importer, { ...options, skipSelf: true })
      if (!original || original.external || original.id.includes('?')) return original
      const path = relative(source, original.id)
      if (path.startsWith('..') || path.startsWith('fork')) return original
      const replacement = resolve(overlay, path)
      const from = resolve(dirname(importer), importer.split('?')[0])
      if (from === replacement || !existsSync(replacement)) return original
      return replacement.replaceAll('\\', '/')
    },
  }
}
