import { execFileSync } from 'node:child_process'
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'

export const name = 'blasto'
export const nativeName = target => '@blasto333/blasto-' + target
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8')
export const version = cargo.match(/^version\s*=\s*"([0-9a-zA-Z.+-]+)"\s*$/m)?.[1]
if (!version) throw new Error('Missing version in Cargo.toml')

const targets = ['linux-x64', 'darwin-arm64', 'win32-x64']
const binary = target => target === 'win32-x64' ? 'blasto.exe' : 'blasto'

// On Windows, npm is a batch shim. Pass only fixed arguments, never user paths.
export function npm(cwd, ...args) {
  execFileSync('npm', [...args, '--offline', '--ignore-scripts', '--no-fund', '--no-audit', '--no-update-notifier'], {
    cwd, shell: process.platform === 'win32',
    stdio: ['ignore', 'ignore', 'inherit'],
    env: { ...process.env, npm_config_cache: join(cwd, '.npm-cache') },
  })
}

function archive(output, metadata, files) {
  const stage = mkdtempSync(join(tmpdir(), 'blasto-pack-'))
  try {
    const manifest = {
      version,
      license: 'MIT',
      files: [...Object.keys(files), 'LICENSE'],
      repository: { type: 'git', url: 'git+https://github.com/blasto333/blasto.git' },
      ...metadata,
    }
    writeFileSync(join(stage, 'package.json'), JSON.stringify(manifest, null, 2) + '\n')
    copyFileSync(new URL('../../LICENSE', import.meta.url), join(stage, 'LICENSE'))
    for (const [file, source] of Object.entries(files)) {
      mkdirSync(dirname(join(stage, file)), { recursive: true })
      copyFileSync(source, join(stage, file))
      if (file !== 'README.md') chmodSync(join(stage, file), 0o755)
    }
    npm(stage, 'pack', '--silent')
    const filename = readdirSync(stage).find(file => file.endsWith('.tgz'))
    if (!filename) throw new Error('npm pack did not produce a tarball')
    mkdirSync(output, { recursive: true })
    copyFileSync(join(stage, filename), join(output, filename))
    return filename
  } finally {
    rmSync(stage, { recursive: true, force: true })
  }
}

export function packNative(output, target, source) {
  if (!targets.includes(target)) throw new Error('Unsupported platform: ' + target)
  const [os, cpu] = target.split('-')
  return archive(output, {
    name: nativeName(target),
    description: 'Native Blasto compiler for ' + target,
    os: [os], cpu: [cpu],
    ...(os === 'linux' ? { libc: ['glibc'] } : {}),
  }, { [binary(target)]: source })
}

// Reject accidental cross-platform mixups. Native tests run on each host before staging.
function verifyBinary(target, path) {
  const b = readFileSync(path)
  const pe = b.length >= 64 ? b.readUInt32LE(60) : 0
  const valid = b.length >= 64 && {
    'linux-x64': b.readUInt32BE(0) === 0x7f454c46 && b[4] === 2 && b[5] === 1 &&
      b.readUInt16LE(18) === 0x3e,
    'darwin-arm64': b.readUInt32LE(0) === 0xfeedfacf && b.readUInt32LE(4) === 0x0100000c,
    'win32-x64': b.readUInt16LE(0) === 0x5a4d && pe + 6 <= b.length &&
      b.readUInt32LE(pe) === 0x4550 && b.readUInt16LE(pe + 4) === 0x8664,
  }[target]
  if (!valid) throw new Error('Expected a ' + target + ' executable at ' + path)
}

export function packLauncher(output, standaloneRoot) {
  const bundled = {}
  if (standaloneRoot) {
    for (const target of targets) {
      const path = join(standaloneRoot, target, binary(target))
      verifyBinary(target, path)
      bundled['native/' + target + '/' + binary(target)] = path
    }
  }
  return archive(output, {
    name,
    description: 'Blasto compiler and CLI for native programs and WASI WebAssembly commands',
    keywords: ['blasto', 'compiler', 'programming-language', 'rust', 'cli', 'webassembly', 'wasi'],
    homepage: 'https://github.com/blasto333/blasto#readme',
    bugs: 'https://github.com/blasto333/blasto/issues',
    engines: { node: '>=22' },
    bin: { blasto: 'blasto.cjs' },
    ...(standaloneRoot
      ? { blastoBundled: targets }
      : { optionalDependencies: Object.fromEntries(targets.map(t => [nativeName(t), version])) }),
  }, {
    'blasto.cjs': new URL('blasto.cjs', import.meta.url),
    'README.md': new URL('README.md', import.meta.url),
    ...bundled,
  })
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2)
  const mode = args[0]?.startsWith('--') ? args.shift() : 'split'
  if (args.length !== 2 || !['--host', '--standalone', 'split'].includes(mode)) {
    throw new Error('Usage: node packaging/npm/pack.mjs [--host <executable> | [--standalone] <artifacts>] <output>')
  }
  const [input, output] = args
  if (mode === '--host') {
    console.log(packNative(output, process.platform + '-' + process.arch, input))
  } else if (mode === 'split') {
    for (const target of targets) console.log(packNative(output, target, join(input, target, binary(target))))
  }
  console.log(packLauncher(output, mode === '--standalone' ? input : undefined))
}
