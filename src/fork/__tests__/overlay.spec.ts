import { describe, expect, it } from 'vitest'
import base from '../overlay-base.json'

const reviewed: Record<string, string> = base
const overlay = import.meta.glob<string>('../overlay/**/*.{ts,tsx}', {
  query: '?raw',
  import: 'default',
  eager: true,
})
const upstream = import.meta.glob<string>(['../../**/*.{ts,tsx}', '!../**'], {
  query: '?raw',
  import: 'default',
  eager: true,
})
const files = Object.keys(overlay)
  .map((path) => path.slice('../overlay/'.length))
  .sort()

async function hash(text: string): Promise<string> {
  const bytes = new TextEncoder().encode(text.replace(/\r\n/g, '\n'))
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes))
  return [...digest.slice(0, 8)].map((byte) => byte.toString(16).padStart(2, '0')).join('')
}

// Replaced upstream files never cause a merge conflict, so this points them out instead.
// After checking what upstream changed, put the reported value into overlay-base.json.
describe('upstream files replaced by the fork', () => {
  it('lists every replacement', () => {
    expect(Object.keys(reviewed).sort()).toEqual(files)
  })

  it.each(files)('%s is unchanged since its last review', async (file) => {
    const original = upstream[`../../${file}`]
    expect(original, `${file} no longer exists upstream`).toBeTypeOf('string')
    expect(await hash(original)).toBe(reviewed[file])
  })
})
