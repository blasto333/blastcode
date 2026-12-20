// Run the real local targets. Keep the plans independent of the Spec checkout.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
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

function run(args, plan) {
  const input = typeof plan === 'string' ? plan : JSON.stringify(plan)
  const result = spawnSync(process.execPath, [runner, ...args], { input, encoding: 'utf8', timeout: 180000 })
  if (result.error) throw result.error
  assert.equal(result.signal, null)
  return result
}

for (const [app, plan, answers] of [
  ['room', room, [2, 0, 5]],
  ['shop', shop, [67, 0, 4252017622]],
  ['cart', cart, [258, 4294836225, 0]],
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
