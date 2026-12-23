import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { closeSync, copyFileSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { name, nativeName, npm, packLauncher, packNative, version } from './pack.mjs'

const standalone = process.argv[2] === '--standalone'
const source = process.argv[standalone ? 3 : 2]
if (!source) throw new Error('Usage: node packaging/npm/smoke.mjs <native-executable> | --standalone <tarball>')
const target = process.platform + '-' + process.arch
const cwd = mkdtempSync(join(tmpdir(), 'blasto npm smoke-'))
const win = process.platform === 'win32'
const cmd = join('node_modules', '.bin', win ? 'blasto.cmd' : 'blasto')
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
  writeFileSync(join(cwd, 'package.json'), '{}')
  if (standalone) {
    copyFileSync(source, join(cwd, 'standalone.tgz'))
    npm(cwd, 'install', '--omit=optional', './standalone.tgz')
    const cli = JSON.parse(readFileSync(join(cwd, 'node_modules', name, 'package.json'), 'utf8'))
    assert.equal(cli.optionalDependencies, undefined)
    assert.ok(cli.blastoBundled.includes(target))
  } else {
    const platform = packNative(cwd, target, source)
    const cli = packLauncher(cwd)
    assert.equal(cli, 'blasto-' + version + '.tgz')
    npm(cwd, 'install', '--include=optional', './' + platform, './' + cli)
  }
  assert.equal(check('--version'), 'blasto ' + version)
  copyFileSync(new URL('../../spec/room.blastospec', import.meta.url), join(cwd, 'room.blastospec'))
  assert.deepEqual(JSON.parse(check('spec', 'check', 'room.blastospec')), { state: 'valid', examples: 2 })
  assert.equal(run('spec', 'check', 'package.json').status, 1)
  check('new', 'hello')
  assert.equal(check('run', 'hello/src/main.blasto'), 'Hello, Blasto!')
  assert.equal(check('hello/src/main.blasto'), 'Hello, Blasto!')
  // A successful launcher must use the current compiler, even when a
  // previous package is already on the machine.
  writeFileSync(join(cwd, 'cart.blasto'), `function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
`)
  assert.equal(check('cart.blasto', '--', '5', '3'), '15')
  writeFileSync(join(cwd, 'old.blasto'), 'fn main() { print(15) }')
  const old = run('check', 'old.blasto', '--json')
  assert.equal(old.status, 1, old.output)
  assert.equal(JSON.parse(old.output).code, 'parse')
  assert.equal(run('unknown-command').status, 1)

  if (!standalone) {
    const native = join(cwd, 'node_modules', nativeName(target))
    const manifest = join(native, 'package.json')
    const pkg = JSON.parse(readFileSync(manifest, 'utf8'))
    writeFileSync(manifest, JSON.stringify({ ...pkg, version: '0.0.0-test' }))
    assert.match(run().output, /Reinstall matching packages/)
    rmSync(native, { recursive: true })
    assert.match(run().output, /--include=optional/)
  }
  console.log('Offline npm install and launcher checks passed for ' + target)
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
