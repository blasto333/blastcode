#!/usr/bin/env node
const { spawn } = require('node:child_process')
const { dirname, join } = require('node:path')
const { name, version, optionalDependencies } = require('./package.json')

function fail(message) {
  console.error('blastc:', message)
  process.exit(1)
}

const target = process.platform + '-' + process.arch
const pkg = name + '-' + target
if (!optionalDependencies[pkg] ||
    (process.platform === 'linux' && !process.report.getReport().header.glibcVersionRuntime)) {
  fail('Unsupported Node platform: ' + target + '. Supported: linux-x64 (glibc), darwin-arm64, win32-x64.')
}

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

const executable = join(dirname(manifest), process.platform === 'win32' ? 'blastc.exe' : 'blastc')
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
