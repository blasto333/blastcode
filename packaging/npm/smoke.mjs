import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { closeSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { name, npm, packLauncher, packNative, version } from './pack.mjs'

const source = process.argv[2]
if (!source) throw new Error('Usage: node packaging/npm/smoke.mjs <native-executable>')
const target = process.platform + '-' + process.arch
const cwd = mkdtempSync(join(tmpdir(), 'blastcode npm smoke-'))
const win = process.platform === 'win32'
const cmd = join('node_modules', '.bin', win ? 'blastc.cmd' : 'blastc')
function run(...args) {
  // Some CI sandboxes restrict pipe-based subprocess capture.
  const output = join(cwd, 'output.log')
  const fd = openSync(output, 'w')
  try {
    const { status, error } = spawnSync(cmd, args, { cwd, shell: win, stdio: ['ignore', fd, fd] })
    if (error) throw error
    return { status, output: readFileSync(output, 'utf8').trim() }
  } finally {
    closeSync(fd)
  }
}

function check(...args) {
  const result = run(...args)
  assert.equal(result.status, 0, result.output)
  return result.output
}

try {
  const platform = packNative(cwd, target, source)
  const cli = packLauncher(cwd)
  writeFileSync(join(cwd, 'package.json'), '{}')
  npm(cwd, 'install', '--include=optional', './' + platform, './' + cli)
  assert.equal(check('--version'), 'blastc ' + version)
  check('new', 'hello')
  assert.equal(check('run', 'hello/src/main.blast'), 'Hello, Blastcode!')
  assert.equal(run('unknown-command').status, 1)

  const native = join(cwd, 'node_modules', name + '-' + target)
  const manifest = join(native, 'package.json')
  const pkg = JSON.parse(readFileSync(manifest, 'utf8'))
  writeFileSync(manifest, JSON.stringify({ ...pkg, version: '0.0.0-test' }))
  assert.match(run().output, /Reinstall matching packages/)
  rmSync(native, { recursive: true })
  assert.match(run().output, /--include=optional/)
  console.log('Offline npm install and launcher checks passed for ' + target)
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
