// Exercise real HTTP requests against two local, independently compiled programs.
import assert from 'node:assert/strict'
import { spawn, execFileSync } from 'node:child_process'
import { once } from 'node:events'
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { connect } from 'node:net'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'
import { menuCases } from './menu-cases.mjs'

const cli = resolve(process.argv[2])
const example = fileURLToPath(new URL('../examples/web.blasto', import.meta.url))
const cwd = mkdtempSync(join(tmpdir(), 'blasto serve-'))
const grouped = process.platform !== 'win32'

function openapi(file) {
  const doc = JSON.parse(execFileSync(cli, ['doc', file, '--openapi'], { cwd }))
  assert.equal(doc.openapi, '3.1.0')
  assert.ok(doc.info.title && doc.info.version)
  for (const item of Object.values(doc.paths)) {
    assert.deepEqual(Object.keys(item), ['get'])
    assert.deepEqual(item.get.security, [])
    assert.deepEqual(Object.keys(item.get.responses), ['200', '400', '500'])
    for (const parameter of item.get.parameters) {
      assert.equal(parameter.required, true)
      assert.equal(parameter.in, 'query')
      assert.equal(parameter.schema.type, 'integer')
      assert.ok(Number.isInteger(parameter.schema.minimum) && parameter.schema.minimum >= 0)
    }
  }
  return doc.paths
}

function ranges(operation) {
  return operation.parameters.map(p => [p.name, p.schema.minimum, p.schema.maximum])
}

// Match each real response to the operation and JSON field in the generated file.
function checkResponse(paths, path, method, status, body) {
  const operation = paths[path.split('?')[0]]?.[method.toLowerCase()]
  if (status === 404 || status === 405) return assert.equal(operation, undefined)
  const response = operation.responses[status]
  assert.ok(response.description)
  const schema = response.content['application/json'].schema
  assert.equal(schema.type, 'object')
  assert.equal(schema.additionalProperties, false)
  assert.deepEqual(Object.keys(body), schema.required)
  assert.deepEqual(Object.keys(schema.properties), schema.required)
  const [field] = schema.required
  const value = body[field]
  const rule = schema.properties[field]
  if (status !== 200) assert.equal(value, rule.const)
  if (rule.type === 'integer') {
    assert.ok(Number.isInteger(value) && value >= rule.minimum && value <= rule.maximum)
  } else {
    assert.equal(rule.type, 'string')
    assert.equal(typeof value, 'string')
  }
}

const binary = join(cwd, process.platform === 'win32' ? 'server.exe' : 'server')

function buildServer(file) {
  execFileSync(cli, ['build', file, '--emit=server', '--release', '-o', binary],
    { cwd, stdio: 'inherit', timeout: 150000 })
  for (const flags of [
    ['--watch-ms', '+1'], ['--watch-ms', '0'], ['--watch-ms', '5', '--watch-ms', '6'],
    ['--threads'], ['--threads', '+2'], ['--threads', '-1'], ['--threads', '1.5'],
    ['--threads', '0'], ['--threads', '65'], ['--threads', '1', '--threads', '2'],
  ]) {
    assert.throws(() => execFileSync(binary, flags, { cwd, timeout: 2500, stdio: 'pipe' }), { status: 1 })
  }
}

async function serve(file, standalone, threads, check, watch = true) {
  const paths = openapi(file)
  const deadline = AbortSignal.timeout(180000)
  const args = standalone ? ['--port', '0'] : ['serve', file, '--port', '0', '--expect-get', '/price', '--expect-get', '/']
  if (standalone && watch) args.push('--watch-ms', '500')
  if (threads !== undefined) args.push('--threads', String(threads))
  const child = spawn(standalone ? binary : cli, args, {
    cwd, detached: grouped, stdio: ['ignore', 'pipe', standalone ? 'pipe' : 'inherit'],
    env: standalone ? { PATH: '', SystemRoot: process.env.SystemRoot } : { ...process.env, TMPDIR: cwd, TEMP: cwd, TMP: cwd },
  })
  let log = ''
  child.stderr?.setEncoding('utf8').on('data', chunk => { log += chunk })
  const closed = once(child, 'close')
  const output = createInterface({ input: child.stdout })
  try {
    const [line] = await Promise.race([
      once(output, 'line', { signal: deadline }),
      closed.then(([code, signal]) => { throw new Error(`Server exited before listening: ${code ?? signal}`) }),
    ])
    const match = /^Listening on (http:\/\/127\.0\.0\.1:([1-9]\d{0,4}))$/.exec(line)
    assert.ok(match && Number(match[2]) <= 65535, line)

    // The native CLI replaces itself with the server on Unix. Count the
    // listener and the requested workers without relying on request timings.
    if (process.platform === 'linux') {
      const tasks = readdirSync('/proc/' + child.pid + '/task')
      assert.equal(tasks.length, threads > 1 ? 1 + threads : 1)
    }

    await check(async (path, status, expected, method = 'GET') => {
      const response = await fetch(match[1] + path, {
        method, redirect: 'error',
        headers: { Cookie: 'sample=ignored', Origin: 'https://example.test' },
        signal: AbortSignal.any([deadline, AbortSignal.timeout(5000)]),
      })
      const body = await response.text()
      assert.equal(response.status, status, `${method} ${path}: ${body}`)
      if (status === 405) assert.equal(response.headers.get('allow'), 'GET')
      assert.match(response.headers.get('content-type') ?? '', /^application\/json(?:;|$)/i)
      assert.equal(response.headers.get('cache-control'), 'no-store')
      assert.equal(response.headers.get('x-content-type-options'), 'nosniff')
      assert.equal(response.headers.get('content-security-policy'),
        "default-src 'none'; base-uri 'none'; frame-ancestors 'none'")
      assert.equal(response.headers.get('referrer-policy'), 'no-referrer')
      assert.equal(response.headers.has('set-cookie'), false)
      for (const name of response.headers.keys()) assert.doesNotMatch(name, /^access-control-allow-/i)
      const json = JSON.parse(body)
      checkResponse(paths, path, method, status, json)
      if (expected !== undefined) assert.deepEqual(json, expected, path)
    }, paths, Number(match[2]))
  } finally {
    output.close()
    // Stop the CLI and its compiled server together, including on assertion failures.
    if (child.pid) {
      try {
        if (grouped) process.kill(-child.pid, 'SIGKILL')
        else child.kill()
      } catch (error) {
        if (error.code !== 'ESRCH') throw error
      }
    }
    await closed
  }
  return log
}

try {
  await serve(example, false, 2, async (request, paths) => {
    assert.deepEqual(Object.keys(paths), ['/', '/price'])
    assert.deepEqual(paths['/'].get.parameters, [])
    assert.equal(paths['/'].get.operationId, 'hello')
    assert.equal(paths['/'].get.description.trim(), 'Return the greeting for the home page.')
    assert.deepEqual(ranges(paths['/price'].get), [['cents', 0, 4294967295], ['pct', 0, 100]])
    await request('/', 200, { message: 'Hello, Blasto!' })
    await request('/price?pct=50&cents=101', 200, { cents: 50 })
    await request('/missing', 404)
    await request('/', 405, undefined, 'POST')
    for (const query of [
      '', 'cents=101', 'pct=50', 'cents=&pct=50', 'cents=101&pct=',
      'cents=101&cents=102&pct=50', 'cents=101&pct=50&pct=50', 'cents=101&pct=50&extra=1',
      'cents=1%30&pct=50', 'cents=+1&pct=50', 'cents=1&&pct=50', 'cents=1.5&pct=50', 'cents=1e2&pct=50', 'cents=-1&pct=50', 'cents=101&pct=abc',
      'cents=4294967296&pct=50', 'cents=101&pct=256', 'cents=101&pct=101',
    ]) {
      await request('/price?' + query, 400)
    }

    // Six parallel requests at a time. Subtract the rounded-up discount as an independent oracle.
    const amounts = [0n, 1n, 99n, 100n, 101n, 4294967295n]
    for (let pct = 0n; pct <= 100n; pct++) {
      await Promise.all(amounts.map(cents => {
        const expected = cents - (cents * pct + 99n) / 100n
        return request(`/price?cents=${cents}&pct=${pct}`, 200, { cents: Number(expected) })
      }))
    }
  })

  // Include the menu example's routes and main in the same standalone build.
  const menu = readFileSync(new URL('../examples/menu.blasto', import.meta.url), 'utf8')
  writeFileSync(join(cwd, 'custom.blasto'), `@GET("/double")
function twice(n: u8): u8 { return n * 2; }
@GET("/triple")
function triple(n: u8): u8 { return n * 3; }
/// Say "hello" to π.
/// [link](path) <b>text</b>
@GET("/group/count", "seats")
function group_seats(n: u16): u16 { return n; }
function count(n: u32): u32 {
    let total = 0;
    for (let i = 0; i < n; i++) {
        total = total + 1;
    }
    return total;
}
@GET("/tickets", "label")
function tickets(n: u8): string {
    const shop = "Tea & Cake";
    const many = n > 1;
    return html.template("<p>{{ shop }} / {{ n }} ticket{% if many %}s{% endif %}</p>");
}
@GET("/repeat")
function repeat(n: u32): u32 { return count(n) + count(n); }
@GET("/price", "price", item >= 1 && item <= 3)
function price(item: u8): u32 { return [12, 0, 9][u32(item) - 1]; }
@GET("/share", "share", item >= 1)
function share(total: u16, item: u8): u16 { return total / u16(item); }
${menu}
`)
  // Values 0 and 4 would trap if they reached the /price handler. The same
  // requests must fail before dispatch in CGI and in a long-running server.
  const bad = { error: 'invalid_request' }
  const queries = [
    ['/price?item=1', 200, { price: 12 }],
    ['/price?item=0', 400, bad],
    ['/price?item=4', 400, bad],
    ['/price?item=1&item=2', 400, bad],
    ['/price?id=1', 400, bad],
    ['/price?item=2', 200, { price: 0 }],
    ['/price?item=3', 200, { price: 9 }],
    ['/share?item=0&total=10', 400, bad],
    ['/share?total=10&item=256', 400, bad],
    ['/share?total=0&item=1', 200, { share: 0 }],
    ['/share?item=255&total=65535', 200, { share: 257 }],
  ]
  const cgi = join(cwd, process.platform === 'win32' ? 'shop.cgi.exe' : 'shop.cgi')
  execFileSync(cli, ['build', 'custom.blasto', '--emit=cgi', '-o', cgi], { cwd })
  for (const [path, status, expected] of queries) {
    const [route, query] = path.split('?')
    const response = execFileSync(cgi, [], {
      cwd, encoding: 'utf8',
      env: { REQUEST_METHOD: 'GET', PATH_INFO: route, QUERY_STRING: query, SystemRoot: process.env.SystemRoot },
    })
    const [headers, body] = response.split('\r\n\r\n')
    assert.match(headers, new RegExp(`^Status: ${status} `), path)
    assert.deepEqual(JSON.parse(body), expected, path)
  }
  buildServer('custom.blasto')
  for (const threads of [undefined, 1]) {
    // A single event loop can finish another request while waiting for bytes.
    await serve('custom.blasto', true, threads, async (request, paths, port) => {
      const slow = connect(port, '127.0.0.1')
      try {
        await once(slow, 'connect')
        let reply = ''
        slow.setEncoding('utf8').on('data', chunk => { reply += chunk })
        slow.write('GET /price?item=1 HTTP/1.1\r\nHost: localhost\r\n')
        await request('/price?item=2', 200, { price: 0 })
        const end = once(slow, 'end', { signal: AbortSignal.timeout(5000) })
        slow.write('\r\n')
        await end
        assert.match(reply, /^HTTP\/1\.1 200 /)
        assert.deepEqual(JSON.parse(reply.split('\r\n\r\n')[1]), { price: 12 })
      } finally {
        slow.destroy()
      }
    })
  }
  async function checkRoutes(request, paths) {
    assert.deepEqual(ranges(paths['/price'].get), [['item', 1, 3]])
    assert.deepEqual(ranges(paths['/share'].get), [['total', 0, 65535], ['item', 1, 255]])
    for (const args of queries) await request(...args)

    const lookup = paths['/menu'].get
    assert.equal(lookup.operationId, 'menu')
    assert.deepEqual(ranges(lookup), [['position', 0, 4294967295]])
    for (const [position, status, body] of menuCases) {
      await request('/menu?position=' + position, status, body)
    }

    const count = paths['/group/count'].get
    assert.equal(count.description, '    Say "hello" to π.\n    [link](path) <b>text</b>\n')
    assert.deepEqual(ranges(count), [['n', 0, 65535]])
    assert.deepEqual(ranges(paths['/repeat'].get), [['n', 0, 4294967295]])
    for (const path of ['/double', '/triple', '/tickets']) {
      assert.deepEqual(ranges(paths[path].get), [['n', 0, 255]])
    }
    await request('/group/count?n=65535', 200, { seats: 65535 })
    await request('/group/count?n=65536', 400, { error: 'invalid_request' })
    await request('/tickets?n=1', 200, { label: '<p>Tea &amp; Cake / 1 ticket</p>' })
    await request('/tickets?n=2', 200, { label: '<p>Tea &amp; Cake / 2 tickets</p>' })
    await request('/double?n=7', 200, { result: 14 })
    await request('/private-name?secret=value', 404)
    await request('/double?n=128', 500, { error: 'calculation_failed' })
    await request('/double?n=128', 500)
    await request('/double?n=127', 200, { result: 254 })
    await request('/double?n=128', 500)
    await request('/triple?n=255', 500)
    for (let i = 0; i < 3; i++) await request('/double?n=128', 500)
    await request('/double?n=secret', 400)
    for (let i = 0; i < 3; i++) await request('/double?n=128', 500)
    for (let i = 0; i < 5; i++) await request('/double?n=128', 500)
    await request('/double?n=3', 200, { result: 6 })
    // Both helper calls share a budget. Each new request gets a fresh one,
    // including after a panic and when several requests arrive together.
    await request('/repeat?n=500000', 200, { result: 1000000 })
    await request('/repeat?n=500001', 500)
    await Promise.all([0, 1, 500000, 500000].map(n =>
      request('/repeat?n=' + n, 200, { result: n * 2 })))
  }
  // Even with monitoring off, caught failures must not print a panic payload.
  const quiet = await serve('custom.blasto', true, 2, async request => {
    await request('/double?n=128', 500, { error: 'calculation_failed' })
    await request('/double?n=3', 200, { result: 6 })
  }, false)
  assert.equal(quiet, '')
  const panic = { schema: 'blasto.watch.v1', event: 'panic', handler: 'twice' }
  const repeated = { ...panic, event: 'repeated_500', count: 3 }
  // No query values, request paths or Rust panic details may reach stderr.
  for (const threads of [undefined, 2]) {
    const log = await serve('custom.blasto', true, threads, checkRoutes)
    assert.deepEqual(log.trim().split(/\r?\n/).map(line => JSON.parse(line)), [
      panic, panic, panic, { ...panic, handler: 'triple' }, panic, panic, repeated, panic,
      panic, panic, panic, repeated, panic, // Capped at ten panics for twice.
      { ...panic, handler: 'repeat' },
    ])
  }
  console.log('HTTP, CGI and OpenAPI checks passed, including 606 prices, menu lookups, query ranges and overflow recovery.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
