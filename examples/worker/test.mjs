import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { handle } from './adapter.mjs'
import routes from './build/routes.mjs'

const local = process.argv[2] === '--local'
const modules = routes.map((_, i) =>
  new WebAssembly.Module(readFileSync(new URL('./build/' + i + '.wasm', import.meta.url))))

async function check(path, status, body, method = 'GET') {
  const request = new Request('http://127.0.0.1:8844' + path, { method, redirect: 'error' })
  const response = local ? await fetch(request, { signal: AbortSignal.timeout(5000) }) : handle(request, modules)
  assert.equal(response.status, status, path)
  assert.match(response.headers.get('content-type'), /^application\/json/)
  if (status === 405) assert.equal(response.headers.get('allow'), 'GET')
  assert.deepEqual(await response.json(), body, path)
}

await check('/', 200, { message: 'Hello, Blasto!' })
await check('/price?pct=50&cents=101', 200, { cents: 50 })
await check('/missing', 404, { error: 'not_found' })
await check('/', 405, { error: 'method_not_allowed' }, 'POST')
for (const path of [
  '/?extra=1', '/price', '/price/', '/price?cents=101', '/price?cents=1&pct=',
  '/price?cents=0&cents=1&pct=0', '/price?cents=1&pct=1&more=1',
  '/price?cents=4294967296&pct=5', '/price?cents=100&pct=101',
  '/price?cents=1e2&pct=50', '/price?cents=%31&pct=50', '/price?cents=1&pct=-1',
]) await check(path, 400, { error: 'invalid_request' })

// Independent oracle subtracts the rounded-up discount.
for (let pct = 0n; pct <= 100n; pct++) {
  await Promise.all([0n, 1n, 99n, 100n, 101n, 4294967295n].map(cents => {
    const expected = cents - (cents * pct + 99n) / 100n
    return check('/price?cents=' + cents + '&pct=' + pct, 200, { cents: Number(expected) })
  }))
}
console.log((local ? 'Wrangler' : 'Node') + ' passed both routes, validation and 606 prices.')
