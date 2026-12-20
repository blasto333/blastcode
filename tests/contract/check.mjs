import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { checkOutput, compile, workerFor } from './targets.mjs'

const file = fileURLToPath(new URL('shop.blasto', import.meta.url))
const cases = [
  { id: 'discount', cents: 500, pct: 20, expected: 400 },
  { id: 'empty', cents: 0, pct: 20, expected: 0 },
]
const contract = [{
  method: 'GET', path: '/price', field: 'cents', result: 'u32',
  params: [{ name: 'cents', max: 4294967295 }, { name: 'pct', max: 100 }],
}]

async function getPrice(worker, cents, pct) {
  const response = await worker.request('cents=' + cents + '&pct=' + pct)
  assert.equal(response.status, 200)
  const body = await response.json()
  assert.deepEqual(Object.keys(body), ['cents'])
  return body.cents
}

function checkRoutes(routes) {
  assert.deepEqual(routes, contract, 'The shop.price.v1 route changed')
}

async function verify(dir) {
  const commands = compile(file, dir)
  const worker = await workerFor(file, join(dir, 'worker'), '/price')
  checkRoutes(worker.routes)
  const results = []
  for (const { id, cents, pct, expected } of cases) {
    const actual = await getPrice(worker, cents, pct)
    assert.equal(actual, expected, id)
    checkOutput(commands, [cents, pct], actual)
    results.push({ id, actual })
  }
  assert.equal(await getPrice(worker, 500, 100), 0)
  for (const query of ['cents=500&pct=101', 'cents=500', 'cents=500&pct=20&pct=20']) {
    assert.equal((await worker.request(query)).status, 400)
  }

  // Both examples still pass after a change that silently drops 100% discounts.
  const changed = join(dir, 'changed.blasto')
  writeFileSync(changed, readFileSync(file, 'utf8').replace('pct <= 100', 'pct <= 99'), { flag: 'wx' })
  const narrower = await workerFor(changed, join(dir, 'narrower'), '/price')
  for (const { cents, pct, expected } of cases) {
    assert.equal(await getPrice(narrower, cents, pct), expected)
  }
  assert.equal((await narrower.request('cents=500&pct=100')).status, 400)
  assert.throws(() => checkRoutes(narrower.routes), /shop\.price\.v1 route changed/)
  return { version: 1, operation: 'shop.price.v1', revision: 1, results }
}

const dir = mkdtempSync(join(tmpdir(), 'blasto-shop-'))
try {
  console.log(JSON.stringify(await verify(dir)))
} finally {
  rmSync(dir, { recursive: true, force: true })
}
