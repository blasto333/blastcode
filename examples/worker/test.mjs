import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { registerHooks } from 'node:module'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { menuCases } from '../../tests/menu-cases.mjs'
import { spawnSync } from 'node:child_process'

// Node normally tries to link the WASI imports itself. Model Wrangler's static
// .wasm import just for this file, then run the compiler-generated Worker as-is.
async function loadWorker(entry = new URL('./build/worker.mjs', import.meta.url)) {
  const wasm = new URL('program.wasm', entry).href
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
    const worker = await import(entry.href)
    assert.equal(worker.default.fetch, worker.handle)
    return worker.default
  } finally {
    hooks.deregister()
  }
}

const local = process.argv[2] === '--local'
const worker = local ? null : await loadWorker()
const routes = JSON.parse(readFileSync(new URL('./build/routes.json', import.meta.url), 'utf8'))
assert.deepEqual(routes.map(route => route.path), ['/', '/price'])

// The preflight must describe exactly the routes the real build emitted.
if (!local) {
  const cli = fileURLToPath(new URL('../../target/release/blasto' + (process.platform === 'win32' ? '.exe' : ''), import.meta.url))
  const file = fileURLToPath(new URL('../web.blasto', import.meta.url))
  const check = spawnSync(cli, ['doctor', '--target=cloudflare-workers', file, '--json', '--expect-get', '/', '--expect-get', '/price'], { encoding: 'utf8' })
  assert.equal(check.status, 0, check.stderr || check.stdout)
  assert.deepEqual(JSON.parse(check.stdout), {
    ok: true, schema: 'blasto.doctor.v1', target: 'cloudflare-workers',
    rust_target: 'wasm32-wasip1', file, routes,
  })

  const cwd = mkdtempSync(join(tmpdir(), 'blasto-doctor-'))
  try {
    // A route with valid syntax still needs a real WASI type check.
    writeFileSync(join(cwd, 'bad.blasto'), '@GET("/")\nfunction seats(): u8 { return "hello"; }\nfunction main(): void {}')
    const bad = spawnSync(cli, ['doctor', '--target=cloudflare-workers', 'bad.blasto', '--json'], { cwd, encoding: 'utf8' })
    assert.equal(bad.status, 1, bad.stderr || bad.stdout)
    const diagnostic = JSON.parse(bad.stdout)
    assert.equal(diagnostic.code, 'compile')
    assert.equal(diagnostic.line, 2)
    assert.deepEqual(readdirSync(cwd), ['bad.blasto'])

    writeFileSync(join(cwd, 'split.blasto'), '@GET("/split") function split(n: u8): u8 { return 12 / n; } function main(): void {}')
    const split = spawnSync(cli, ['build', 'split.blasto', '--emit=worker', '--release', '-o', 'split'],
      { cwd, encoding: 'utf8', timeout: 60000 })
    assert.equal(split.status, 0, split.stderr)
    const service = await loadWorker(pathToFileURL(join(cwd, 'split', 'worker.mjs')))
    const failure = await service.fetch(new Request('https://example.test/split?n=0'))
    assert.equal(failure.status, 500)
    checkHeaders(failure)
    assert.deepEqual(await failure.json(), { error: 'calculation_failed' })

    // Use the same requests as the standalone server, including a successful
    // lookup after rejected input. No deployed Worker or web server is needed.
    const menuFile = fileURLToPath(new URL('../menu.blasto', import.meta.url))
    const cgi = process.platform === 'win32' ? 'menu.exe' : 'menu.cgi'
    for (const [target, out] of [['worker', 'menu-worker'], ['cgi', cgi]]) {
      const built = spawnSync(cli, ['build', menuFile, '--emit=' + target, '--expect-get', '/menu', '--release', '-o', out],
        { cwd, encoding: 'utf8', timeout: 60000 })
      assert.equal(built.status, 0, built.stderr)
    }
    const menuWorker = await loadWorker(pathToFileURL(join(cwd, 'menu-worker', 'worker.mjs')))
    for (const [position, status, body] of menuCases) {
      const query = 'position=' + position
      const response = await menuWorker.fetch(new Request('https://example.test/menu?' + query))
      assert.equal(response.status, status)
      assert.deepEqual(await response.json(), body)
      const result = spawnSync(join(cwd, cgi), [], {
        cwd, encoding: 'utf8', timeout: 5000,
        env: { REQUEST_METHOD: 'GET', PATH_INFO: '/menu', QUERY_STRING: query },
      })
      assert.equal(result.status, 0, result.stderr)
      const [headers, json] = result.stdout.split('\r\n\r\n')
      assert.ok(headers.startsWith('Status: ' + status + ' '), headers)
      assert.deepEqual(JSON.parse(json), body)
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true })
  }

  // Direct module invocations must reject missing, extra and out-of-range arguments.
  const runner = fileURLToPath(new URL('../../tests/wasi.mjs', import.meta.url))
  const program = fileURLToPath(new URL('./build/program.wasm', import.meta.url))
  for (const args of [[], ['2'], ['0', 'extra'], ['1', '20'], ['1', '3', '101'], ['1', '4294967296', '0']]) {
    const result = spawnSync(process.execPath, ['--no-warnings', runner, program, ...args], {
      encoding: 'utf8', timeout: 10000,
    })
    assert.equal(result.status, 2, result.stderr)
    assert.equal(result.stdout, '')
  }
}

async function check(path, status, body, method = 'GET') {
  const request = new Request('http://127.0.0.1:8844' + path, {
    method, redirect: 'error',
    headers: { Cookie: 'sample=ignored', Origin: 'https://example.test' },
  })
  const response = local ? await fetch(request, { signal: AbortSignal.timeout(5000) }) : await worker.fetch(request)
  assert.equal(response.status, status, path)
  checkHeaders(response)
  if (status === 405) assert.equal(response.headers.get('allow'), 'GET')
  assert.deepEqual(await response.json(), body, path)
}

function checkHeaders(response) {
  assert.match(response.headers.get('content-type'), /^application\/json/)
  assert.equal(response.headers.get('cache-control'), 'no-store')
  assert.equal(response.headers.get('x-content-type-options'), 'nosniff')
  assert.equal(response.headers.get('content-security-policy'),
    "default-src 'none'; base-uri 'none'; frame-ancestors 'none'")
  assert.equal(response.headers.get('referrer-policy'), 'no-referrer')
  assert.equal(response.headers.has('set-cookie'), false)
  for (const name of response.headers.keys()) assert.doesNotMatch(name, /^access-control-allow-/i)
}

await check('/', 200, { message: 'Hello, Blasto!' })
await check('/price?pct=50&cents=101', 200, { cents: 50 })
await check('/price?cents=0005&pct=0', 200, { cents: 5 })
await check('/missing', 404, { error: 'not_found' })
await check('/', 405, { error: 'method_not_allowed' }, 'POST')
for (const path of [
  '/?extra=1', '/%70rice', '//price', '/price', '/price/', '/price?cents=101', '/price?cents=1&pct=',
  '/price?cents=0&cents=1&pct=0', '/price?cents=1&pct=1&more=1',
  '/price?cents=4294967296&pct=5', '/price?cents=100&pct=101',
  '/price?cents=0&pct=50&pct=10', '/price?cents=2&pct=0&', '/price?cents=3.5&pct=20',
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
