// Run the real local targets. Keep the plans independent of the Spec checkout.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

const runner = fileURLToPath(new URL('./measure.mjs', import.meta.url))
const seats = { min: 0, max: 5 }
const cents = { min: 0, max: 4294967295 }
const room = {
  version: 2, operation: 'room.seats.v1', revision: 1,
  inputs: { guests: seats }, output: seats,
  cases: [
    { id: 'two', inputs: { guests: 3 } }, // Same ID as the demo, different input.
    { id: 'last', inputs: { guests: 5 } },
    { id: 'none', inputs: { guests: 0 } },
  ],
}
const shop = {
  version: 2, operation: 'shop.price.v1', revision: 1,
  inputs: { pct: { min: 0, max: 100 }, cents }, output: cents,
  cases: [
    { id: 'sale', inputs: { pct: 33, cents: 101 } }, // Deliberately reverse argument order.
    { id: 'free', inputs: { cents: 500, pct: 100 } },
    { id: 'large', inputs: { cents: 4294967295, pct: 1 } },
  ],
}
const cart = {
  version: 2, operation: 'cart.total.v1', revision: 1,
  inputs: {
    price: { min: 0, max: 65535, unit: 'cents' },
    quantity: { min: 0, max: 65535, unit: 'items' },
  },
  output: { ...cents, unit: 'cents' },
  cases: [
    { id: 'pair', inputs: { price: 129, quantity: 2 } },
    { id: 'max', inputs: { price: 65535, quantity: 65535 } },
    { id: 'free', inputs: { price: 0, quantity: 3 } },
  ],
}
const catalog = {
  version: 3, operation: 'catalog.price.v1', revision: 1,
  inputs: { item: { min: 1, max: 3, unit: 'item-id' } },
  output: { ...cents, unit: 'cents', allowMissing: true },
  // Neither an ID nor its position in the plan identifies a price.
  cases: [
    { id: 'item-1', inputs: { item: 3 } },
    { id: 'other', inputs: { item: 1 } },
    { id: 'item-3', inputs: { item: 2 } },
  ],
}

function run(args, plan, script = runner) {
  const input = typeof plan === 'string' ? plan : JSON.stringify(plan)
  const result = spawnSync(process.execPath, [script, ...args], { input, encoding: 'utf8', timeout: 180000 })
  if (result.error) throw result.error
  assert.equal(result.signal, null)
  return result
}

for (const [app, plan, answers] of [
  ['room', room, [2, 0, 5]],
  ['shop', shop, [67, 0, 4252017622]],
  ['cart', cart, [258, 4294836225, 0]],
  ['catalog', catalog, [{ missing: true }, 500, 0]],
]) {
  for (const target of ['blasto-native', 'blasto-wasi', 'blasto-worker', 'blasto-browser']) {
    if (app === 'cart' && target === 'blasto-browser') continue
    test(`${app} reports measured arguments and results on ${target}`, () => {
      const { status, stdout, stderr } = run([app, target], plan)
      assert.equal(status, 0, stderr)
      const { cases, ...header } = plan
      const results = cases.map((item, i) => ({ ...item, actual: answers[i] }))
      assert.deepEqual(JSON.parse(stdout), { ...header, target, results })
    })
  }
}

function reject(plan, app = 'room', target = 'blasto-native', ...extra) {
  const { status, stdout } = run([app, target, ...extra], plan)
  assert.notEqual(status, 0, `accepted ${app} ${target} ${JSON.stringify(plan).slice(0, 400)}`)
  assert.equal(stdout, '')
}

test('only the caller can select a supported program and target', () => {
  reject(room, '../room')
  reject(room, 'room', '--help')
  reject(room, 'room', 'blasto-wasi', 'extra')
  reject(room, 'shop')
  reject(cart, 'cart', 'blasto-browser')
  reject({ ...room, operation: '../room.blasto' })
  reject({ ...room, target: 'blasto-worker' })
  reject({ ...room, command: 'run' })
})

test('stale revisions, bounds and units cannot describe a run', () => {
  reject({ ...room, version: 1 })
  reject({ ...room, revision: 2 })
  reject({ ...room, output: { ...seats, max: 6 } })
  reject({ ...room, inputs: { guests: { ...seats, max: 6 } } })
  reject({ ...cart, output: cents }, 'cart')
  reject({ ...cart, inputs: { ...cart.inputs, price: { ...cart.inputs.price, unit: 'dollars' } } }, 'cart')
})

test('only the reviewed catalog plan permits a missing result', () => {
  for (const change of [
    { version: 2 }, { operation: shop.operation }, { revision: 2 }, { target: 'blasto-worker' },
    { output: cart.output }, // Same units and bounds, no missing policy.
    ...[false, 1, null, 'true'].map(allowMissing => ({ output: { ...catalog.output, allowMissing } })),
    { output: { ...catalog.output, unit: 'dollars' } },
    { output: { ...catalog.output, max: 500 } },
  ]) reject({ ...catalog, ...change }, 'catalog')
  for (const change of [{ min: 0 }, { max: 4 }, { unit: 'items' }, { allowMissing: true }]) {
    reject({ ...catalog, inputs: { item: { ...catalog.inputs.item, ...change } } }, 'catalog')
  }
  reject({ ...cart, output: catalog.output }, 'cart')
  reject({ ...cart, version: 3, output: catalog.output }, 'cart')
})

test('invalid catalog inputs and supplied answers never become missing prices', () => {
  const [first, last] = catalog.cases
  for (const item of [0, 4, null, '2', { missing: true }]) {
    reject({ ...catalog, cases: [first, { ...last, inputs: { item } }] }, 'catalog')
  }
  for (const extra of [{ actual: { missing: true } }, { expected: 0 }]) {
    reject({ ...catalog, cases: [first, { ...last, ...extra }] }, 'catalog')
  }
})

test('a failed final lookup discards earlier measurements on every target', t => {
  // Only the test controls this disposable checkout. A plan cannot select code.
  const root = mkdtempSync(join(tmpdir(), 'blasto-lookup-'))
  t.after(() => rmSync(root, { recursive: true, force: true }))
  for (const file of ['tests/contract/measure.mjs', 'tests/contract/targets.mjs', 'tests/wasi.mjs',
    'examples/catalog/price.blasto', 'target/release/blasto' + (process.platform === 'win32' ? '.exe' : '')]) {
    mkdirSync(dirname(join(root, file)), { recursive: true })
    copyFileSync(new URL('../../' + file, import.meta.url), join(root, file))
  }
  const source = join(root, 'examples/catalog/price.blasto')
  const original = readFileSync(source, 'utf8')
  const measure = (target, plan = catalog) => run(['catalog', target], plan, join(root, 'tests/contract/measure.mjs'))
  const targets = ['blasto-native', 'blasto-wasi', 'blasto-worker', 'blasto-browser']

  function fails(program, target) {
    assert.notEqual(program, original)
    writeFileSync(source, program)
    const result = measure(target)
    assert.equal(result.status, 1, target)
    assert.equal(result.stdout, '')
    assert.doesNotMatch(result.stderr, /private-marker/)
  }
  // The third case calls item 2. A checked division by zero must stop the run.
  const change = value => original.replace('return JSON.stringify(price.cents);',
    'return item === 2 ? ' + value + ' : JSON.stringify(price.cents);')
  const trap = change('JSON.stringify(1 / (item - 2))')
  for (const target of targets) {
    writeFileSync(source, trap)
    const prefix = measure(target, { ...catalog, cases: catalog.cases.slice(0, 2) })
    assert.equal(prefix.status, 0, prefix.stderr)
    assert.deepEqual(JSON.parse(prefix.stdout).results.map(row => row.actual), [{ missing: true }, 500])
    fails(trap, target)
    for (const value of ['missing\r', '0\r']) fails(change(JSON.stringify(value)), target)
  }
  for (const value of ['00', '0.0', '4294967296', 'missing ', 'private-marker']) {
    fails(change(JSON.stringify(value)), 'blasto-native')
  }
  fails(original.replace('item >= 1 && ', ''), 'blasto-native')
})

test('invalid cases, including a bad final case, leave no partial report', () => {
  const [first, second] = room.cases
  for (const cases of [
    [], [first, { ...second, id: first.id }], [first, { ...second, inputs: first.inputs }],
    [{ ...first, id: 'bad id' }], [{ ...first, expected: 2 }], [{ ...first, actual: 2 }],
    [first, { ...second, inputs: {} }], [{ ...first, inputs: { guests: 3, extra: 1 } }],
  ]) reject({ ...room, cases })
  for (const guests of [6, -1, true, null, '1']) {
    reject({ ...room, cases: [first, { ...second, inputs: { guests } }] })
  }
  const cases = Array.from({ length: 65 }, (_, cents) => ({ id: 'n' + cents, inputs: { cents, pct: 1 } }))
  reject({ ...shop, cases }, 'shop')
})

test('check the original JSON before numbers round or duplicate keys disappear', () => {
  const raw = JSON.stringify(room)
  for (const token of ['-0', '3.0', '3e0', '3.00000000000000001', '2,"gue\\u0073ts":3']) {
    reject(raw.replace('"guests":3', '"guests":' + token))
  }
  reject(raw.replace('"version":2', '"version":1,"version":2'))
  reject(raw + '{}')
  reject(raw.padEnd(65537))
})
