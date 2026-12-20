// Run only this reviewed fixture with a locally built compiler. No model or network.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const local = path => fileURLToPath(new URL(path, import.meta.url))
export const cli = local('../../target/release/' + (process.platform === 'win32' ? 'blasto.exe' : 'blasto'))
const run = (bin, ...args) => execFileSync(bin, args, { encoding: 'utf8', timeout: 90000 })

// Supply Wrangler's static Wasm import to the compiler's Worker host under Node.
export async function workerFor(source, dir, path) {
  const info = JSON.parse(run(cli, 'doctor', '--target=cloudflare-workers', source, '--json'))
  run(cli, 'build', source, '--release', '--emit=worker', '-o', dir)
  const routes = JSON.parse(readFileSync(join(dir, 'routes.json'), 'utf8'))
  assert.deepEqual(info, {
    ok: true, schema: 'blasto.doctor.v1', target: 'cloudflare-workers',
    rust_target: 'wasm32-wasip1', file: source, routes,
  })
  const wasm = pathToFileURL(join(dir, 'program.wasm')).href
  const hooks = registerHooks({
    load(url, context, next) {
      if (url !== wasm) return next(url, context)
      return {
        format: 'module', shortCircuit: true,
        source: `import { readFileSync } from 'node:fs'
          export default new WebAssembly.Module(readFileSync(new URL(import.meta.url)))`,
      }
    },
  })
  try {
    const { default: worker } = await import(pathToFileURL(join(dir, 'worker.mjs')))
    return { routes, request: query => worker.fetch(new Request('https://example.test' + path + '?' + query)) }
  } finally {
    hooks.deregister()
  }
}

export function compile(source, dir) {
  const native = join(dir, process.platform === 'win32' ? 'example.exe' : 'example')
  const wasi = join(dir, 'example.wasm')
  run(cli, 'build', source, '--release', '-o', native)
  run(cli, 'build', source, '--release', '--target', 'wasm32-wasip1', '-o', wasi)
  return [
    [native],
    [process.execPath, '--no-warnings', local('../wasi.mjs'), wasi],
  ]
}

export function checkOutput(commands, args, actual) {
  for (const [bin, ...prefix] of commands) {
    const output = run(bin, ...prefix, ...args.map(String))
    assert.equal(output.replaceAll('\r\n', '\n'), actual + '\n', bin + ' ' + args.join(' '))
  }
}
