import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs } from 'node:util'
import { lower } from './lower.mjs'

const blasto = fileURLToPath(new URL('../../target/release/blasto', import.meta.url))

const compilerIO = { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }

function main() {
  const { values: { api, target, output, expanded }, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      api: { type: 'string', default: 'familiar' },
      expanded: { type: 'boolean', default: false },
      target: { type: 'string' },
      output: { type: 'string', short: 'o' }
    }
  })
  const [command, file] = positionals
  if (positionals.length !== 2 || !['lower', 'check', 'build'].includes(command) ||
      !file.endsWith('.ts') || (command === 'build' ? !output : output !== undefined || target !== undefined) ||
      (target !== undefined && target !== 'wasm32-wasip1')) {
    throw Error('Usage: node cli.mjs lower|check|build file.ts [--api familiar|syntax] [--expanded] [build only: -o PATH [--target wasm32-wasip1]]')
  }
  if (output && /\.(ts|blasto)$/i.test(resolve(output))) throw Error('Build output cannot be a source file')
  const { code, locations } = lower(readFileSync(file, 'utf8'), file, api, expanded)
  if (command === 'lower') return process.stdout.write(code)
  const dir = mkdtempSync(join(tmpdir(), 'ts-blasto-'))
  try {
    const path = join(dir, 'program.blasto')
    writeFileSync(path, code)
    const check = spawnSync(blasto, ['check', path, '--json'], compilerIO)
    if (check.error) throw check.error
    if (check.status !== 0) {
      if (!check.stdout) throw Error(check.stderr || 'Blasto check failed')
      const problem = JSON.parse(check.stdout)
      throw Error(`${locations[problem.line - 1] ?? file}: ${problem.message}`)
    }
    if (command === 'build') {
      const args = ['build', path, '-o', resolve(output)]
      if (target) args.push('--target', target)
      const build = spawnSync(blasto, args, compilerIO)
      if (build.error) throw build.error
      if (build.status !== 0) {
        // Some errors only appear during code generation. build lacks --json.
        const prefix = 'blasto: ' + path
        if (build.stderr.startsWith(prefix)) {
          const detail = build.stderr.slice(prefix.length)
          const match = /^:(\d+)(?::\d+)?:/.exec(detail)
          if (match) throw Error((locations[Number(match[1]) - 1] ?? file) + ':' + detail.slice(match[0].length))
        }
        throw Error(build.stderr.replaceAll(path, () => file))
      }
    }
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}

try {
  main()
} catch (error) {
  console.error(error.message)
  process.exitCode = 1
}
