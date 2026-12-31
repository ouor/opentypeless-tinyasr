// Builds the Tauri updater manifest (latest.json) from signed bundles.
// Usage: node make-latest-json.mjs <version> <owner/repo> <out.json> <dir> [<dir>...]
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { basename, join } from 'node:path'

const [version, repo, outPath, ...dirs] = process.argv.slice(2)
if (!version || !repo || !outPath || dirs.length === 0) {
  console.error('Usage: node make-latest-json.mjs <version> <owner/repo> <out.json> <dir>...')
  process.exit(2)
}

const kinds = [
  { re: /_x64-setup\.exe$/, os: 'windows-x86_64', installer: 'nsis' },
]

const platforms = {}
for (const dir of dirs) {
  for (const name of readdirSync(dir)) {
    if (!name.endsWith('.sig')) continue
    const artifact = name.slice(0, -'.sig'.length)
    const kind = kinds.find((k) => k.re.test(artifact))
    if (!kind) continue
    if (!artifact.includes(`_${version}_`) && !artifact.includes(`-${version}-`)) {
      throw new Error(`Artifact ${artifact} does not match version ${version}`)
    }
    const entry = {
      signature: readFileSync(join(dir, name), 'utf8').trim(),
      url: `https://github.com/${repo}/releases/download/v${version}/${encodeURIComponent(basename(artifact))}`,
    }
    platforms[`${kind.os}-${kind.installer}`] = entry
    if (!platforms[kind.os]) {
      platforms[kind.os] = entry
    }
  }
}

if (!platforms['windows-x86_64']) {
  throw new Error(`Missing platforms; found: ${Object.keys(platforms).join(', ') || 'none'}`)
}

const manifest = {
  version,
  notes: `OpenTypeless v${version}`,
  pub_date: new Date().toISOString(),
  platforms,
}
writeFileSync(outPath, JSON.stringify(manifest, null, 2) + '\n')
console.log(`Wrote ${outPath}: ${Object.keys(platforms).join(', ')}`)
