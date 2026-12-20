// Both builds use these fixed, reviewed sources. No compilation happens in the browser.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const local = path => fileURLToPath(new URL(path, import.meta.url))
const cli = local('../../target/release/' + (process.platform === 'win32' ? 'blasto.exe' : 'blasto'))

export function buildApp() {
  const temp = mkdtempSync(join(tmpdir(), 'blasto-class-'))
  const run = (...args) => execFileSync(cli, args, { cwd: temp, encoding: 'utf8', timeout: 90000 })
  try {
    run('build', local('room.blasto'), '--emit=browser', '--function', 'remaining',
      '--public-get', '--release', '-o', 'bundle')
    return {
      body: run('run', local('page.blasto')),
      css: readFileSync(local('room.css'), 'utf8'),
      ui: readFileSync(local('check-in.mjs'), 'utf8'),
      runtime: readFileSync(join(temp, 'bundle', 'blasto.mjs'), 'utf8'),
      wasm: readFileSync(join(temp, 'bundle', 'program.wasm')),
    }
  } finally {
    rmSync(temp, { recursive: true, force: true })
  }
}

export function page(body, assets) {
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Pottery class · Check-in</title>
  ${assets}
</head>
${body}</html>
`
}
