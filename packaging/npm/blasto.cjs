#!/usr/bin/env node
const { spawn } = require('node:child_process')
const { dirname, join } = require('node:path')
const { version, optionalDependencies, blastoBundled } = require('./package.json')

function fail(message) {
  console.error('blasto:', message)
  process.exit(1)
}

const target = process.platform + '-' + process.arch
const pkg = '@blasto333/blasto-' + target
if (!(blastoBundled?.includes(target) || optionalDependencies?.[pkg] === version) ||
    (process.platform === 'linux' && !process.report.getReport().header.glibcVersionRuntime)) {
  fail('Unsupported Node platform: ' + target + '. Supported: linux-x64 (glibc), darwin-arm64, win32-x64.')
}

function nativeDirectory() {
  if (blastoBundled?.includes(target)) return join(__dirname, 'native', target)
  let manifest
  try {
    manifest = require.resolve(pkg + '/package.json')
  } catch {
    fail('Missing ' + pkg + '@' + version + '. Reinstall with npm --include=optional.')
  }
  const native = require(manifest)
  if (native.name !== pkg || native.version !== version) {
    fail('Expected ' + pkg + '@' + version + '. Reinstall matching packages.')
  }
  return dirname(manifest)
}

const executable = join(nativeDirectory(), process.platform === 'win32' ? 'blasto.exe' : 'blasto')
const child = spawn(executable, process.argv.slice(2), { stdio: 'inherit' })
child.once('error', err => fail(err.message))
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => child.kill(sig))
child.once('exit', (code, signal) => {
  if (signal) {
    process.removeAllListeners(signal)
    process.kill(process.pid, signal)
  } else {
    process.exitCode = code
  }
})
