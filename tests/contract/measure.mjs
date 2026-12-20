// Read an answer-free Spec plan on stdin. Only the two command-line
// choices select the fixed local program and target. Never evaluate plan text.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { cli, workerFor } from './targets.mjs'

const local = path => fileURLToPath(new URL(path, import.meta.url))
const run = (bin, ...args) => execFileSync(bin, args, { encoding: 'utf8', timeout: 90000, stdio: ['ignore', 'pipe', 'pipe'] })
const range = (max, unit) => unit ? { min: 0, max, unit } : { min: 0, max }
const apps = {
  room: {
    file: '../../examples/check-in/room.blasto', operation: 'room.seats.v1',
    helper: 'remaining', path: '/seats', field: 'left',
    params: [['guests', 'u32', range(5)]], output: range(5),
  },
  shop: {
    file: 'shop.blasto', operation: 'shop.price.v1',
    helper: 'price', path: '/price', field: 'cents',
    params: [['cents', 'u32', range(4294967295)], ['pct', 'u8', range(100)]], output: range(4294967295),
  },
  cart: {
    file: '../../examples/migration/cart.blasto', operation: 'cart.total.v1',
    helper: 'checkout', path: '/cart', field: 'total',
    params: [['price', 'u16', range(65535, 'cents')], ['quantity', 'u16', range(65535, 'items')]],
    output: range(4294967295, 'cents'),
  },
  catalog: {
    file: '../../examples/catalog/price.blasto', operation: 'catalog.price.v1',
    helper: 'lookup', path: '/price', field: 'price', version: 3, result: 'string',
    params: [['item', 'u32', { min: 1, max: 3, unit: 'item-id' }]],
    output: { ...range(4294967295, 'cents'), allowMissing: true },
  },
}

class MeasurementError extends Error {}

function check(ok, message) {
  if (!ok) throw new MeasurementError(message)
}

async function readPlan() {
  const chunks = []
  let size = 0
  for await (const chunk of process.stdin) {
    size += chunk.length
    check(size <= 65536, 'Plan exceeds 64 KiB.')
    chunks.push(chunk)
  }
  const text = new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(chunks))
  // As in the Spec checker, compare member counts before and after JSON.parse
  // so duplicate keys cannot disappear, even with different escape spellings.
  let members = text.replace(/"(?:[^"\\]|\\.)*"/g, '').split(':').length - 1
  const plan = JSON.parse(text, (_, value, context) => {
    if (value && typeof value === 'object' && !Array.isArray(value)) members -= Object.keys(value).length
    if (typeof value === 'number') check(/^(0|[1-9]\d*)$/.test(context.source), 'Use unsigned integers.')
    return value
  })
  check(members === 0, 'Duplicate key.')
  return plan
}

function callsFor(plan, header, names) {
  const { cases, ...provided } = plan
  check(isDeepStrictEqual(provided, header), 'Check the version, operation, revision, bounds, units and missing value policy.')
  check(Array.isArray(cases) && cases.length > 0 && cases.length <= 64, 'Expected 1 to 64 cases.')
  const ids = new Set()
  const seen = new Set()
  return cases.map(row => {
    const { id, inputs } = row
    check(isDeepStrictEqual(row, { id, inputs }) && typeof id === 'string' &&
      /^[a-z][a-z0-9_-]{0,47}$/.test(id) && !ids.has(id), 'Invalid case or repeated ID.')
    ids.add(id)
    const args = names.map(name => inputs[name])
    check(isDeepStrictEqual(Object.keys(inputs).sort(), [...names].sort()) &&
      args.every((n, i) => {
        const { min, max } = header.inputs[names[i]]
        return Number.isInteger(n) && n >= min && n <= max
      }),
    'Check the case arguments.')
    check(!seen.has(args.join(',')), 'Repeated inputs.')
    seen.add(args.join(','))
    return { id, args }
  })
}

async function build(app, target, dir) {
  const file = local(app.file)
  const { functions } = JSON.parse(run(cli, 'doc', file, '--json'))
  const handler = functions.find(f => f.name === app.helper)
  const signature = app.params.map(([name, type]) => name + ': ' + type).join(', ')
  const route = {
    method: 'GET', path: app.path, field: app.field, result: app.result ?? 'u32',
    params: app.params.map(([name, , { min, max }]) => min === 0 ? { name, max } : { name, min, max }),
  }
  // A maximum alone cannot tell u8 from a narrower contract on a u32.
  check(handler?.signature === 'function ' + app.helper + '(' + signature + '): ' + route.result &&
    functions.find(f => f.name === 'main')?.signature === 'function main(' + signature + '): void' &&
    isDeepStrictEqual(handler.route, route), 'The program interface changed.')

  const output = join(dir, 'program')
  if (target === 'blasto-worker') {
    const worker = await workerFor(file, output, app.path)
    check(isDeepStrictEqual(worker.routes, [route]), 'Worker routes changed.')
    return async (_, inputs) => {
      const response = await worker.request(new URLSearchParams(inputs).toString())
      check(response.status === 200, 'Worker request failed.')
      const body = await response.json()
      check(isDeepStrictEqual(Object.keys(body), [app.field]), 'Unexpected Worker response.')
      return body[app.field]
    }
  }
  if (target === 'blasto-browser') {
    check(handler.exported, 'No browser export.')
    run(cli, 'build', file, '--release', '--emit=browser', '--function', app.helper, '-o', output)
    const { Blasto } = await import(pathToFileURL(join(output, 'blasto.mjs')))
    const api = await Blasto.load(new WebAssembly.Module(readFileSync(join(output, 'program.wasm'))))
    return args => api[app.helper](...args)
  }
  const wasi = target === 'blasto-wasi'
  const binary = output + (wasi ? '.wasm' : process.platform === 'win32' ? '.exe' : '')
  run(cli, 'build', file, '--release', ...(wasi ? ['--target', 'wasm32-wasip1'] : []), '-o', binary)
  const command = wasi ? [process.execPath, '--no-warnings', local('../wasi.mjs'), binary] : [binary]
  return args => {
    const text = run(...command, ...args.map(String))
    // Rust println! appends one LF. A preceding CR belongs to the result.
    check(/^[^\r\n]*\n$/.test(text), 'Expected one line of output.')
    const value = text.slice(0, -1)
    return route.result === 'string' ? value : decimal(value)
  }
}

function decimal(value) {
  check(typeof value === 'string' && /^(0|[1-9]\d*)$/.test(value), 'Expected unsigned decimal text.')
  return Number(value)
}

function measuredValue(app, value) {
  // Only an explicit successful absence from this reviewed lookup can be missing.
  if (app === apps.catalog) {
    if (value === 'missing') return { missing: true }
    value = decimal(value)
  }
  check(Number.isInteger(value) && value >= app.output.min && value <= app.output.max, 'Invalid result.')
  return value
}

async function measure([name, target, ...extra]) {
  check(!extra.length && Object.hasOwn(apps, name) &&
    ['blasto-native', 'blasto-wasi', 'blasto-worker', 'blasto-browser'].includes(target),
  'Choose room, shop, cart or catalog and a supported Blasto target.')
  const app = apps[name]
  const inputs = Object.fromEntries(app.params.map(([key, , bounds]) => [key, bounds]))
  const header = { version: app.version ?? 2, operation: app.operation, revision: 1, inputs, output: app.output }
  const names = Object.keys(inputs)
  const calls = callsFor(await readPlan(), header, names)
  const dir = mkdtempSync(join(tmpdir(), 'blasto-measure-'))
  try {
    const invoke = await build(app, target, dir)
    const results = []
    for (const { id, args } of calls) {
      const passed = Object.fromEntries(names.map((key, i) => [key, args[i]]))
      const actual = measuredValue(app, await invoke(args, passed))
      results.push({ id, inputs: passed, actual })
    }
    return { ...header, target, results }
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}

try {
  console.log(JSON.stringify(await measure(process.argv.slice(2))))
} catch (error) {
  // Child process errors can include program output. Use fixed messages only.
  console.error(error instanceof MeasurementError ? error.message : 'Invalid plan or measurement.')
  process.exitCode = 1
}
