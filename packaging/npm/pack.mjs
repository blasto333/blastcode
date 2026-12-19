import { execFileSync } from 'node:child_process'
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

export const name = '@blasto333/blastcode'
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8')
export const version = cargo.match(/^version\s*=\s*"([0-9a-zA-Z.+-]+)"\s*$/m)?.[1]
if (!version) throw new Error('Missing version in Cargo.toml')

const targets = ['linux-x64', 'darwin-arm64', 'win32-x64']
const binary = target => target === 'win32-x64' ? 'blastc.exe' : 'blastc'

// On Windows, npm is a batch shim. Pass only fixed arguments, never user paths.
export function npm(cwd, ...args) {
  execFileSync('npm', [...args, '--offline', '--ignore-scripts', '--no-fund', '--no-audit', '--no-update-notifier'], {
    cwd, shell: process.platform === 'win32',
    stdio: ['ignore', 'ignore', 'inherit'],
    env: { ...process.env, npm_config_cache: join(cwd, '.npm-cache') },
  })
}

function archive(output, metadata, files) {
  const stage = mkdtempSync(join(tmpdir(), 'blastcode-pack-'))
  try {
    const manifest = {
      version,
      files: Object.keys(files),
      repository: { type: 'git', url: 'git+https://github.com/blasto333/blastcode.git' },
      ...metadata,
    }
    writeFileSync(join(stage, 'package.json'), JSON.stringify(manifest, null, 2) + '\n')
    for (const [file, source] of Object.entries(files)) {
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
    name: name + '-' + target,
    description: 'Native Blastcode compiler for ' + target,
    os: [os], cpu: [cpu],
    ...(os === 'linux' ? { libc: ['glibc'] } : {}),
  }, { [binary(target)]: source })
}

export function packLauncher(output) {
  return archive(output, {
    name,
    description: 'Blastcode compiler CLI',
    engines: { node: '>=22' },
    bin: { blastc: 'blastc.cjs' },
    optionalDependencies: Object.fromEntries(targets.map(t => [name + '-' + t, version])),
  }, {
    'blastc.cjs': new URL('blastc.cjs', import.meta.url),
    'README.md': new URL('README.md', import.meta.url),
  })
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2)
  const local = args[0] === '--host'
  if (local) args.shift()
  if (args.length !== 2) throw new Error('Usage: node packaging/npm/pack.mjs [--host <executable> | <artifacts>] <output>')
  const [input, output] = args
  if (local) {
    console.log(packNative(output, process.platform + '-' + process.arch, input))
  } else {
    for (const target of targets) console.log(packNative(output, target, join(input, target, binary(target))))
  }
  console.log(packLauncher(output))
}
