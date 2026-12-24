// Build a real Worker and call local servers through it. No Cloudflare account
// or outside service is used. Node's SQLite stands in for a D1 database.
// Usage: node tests/stdlib_worker.mjs target/release/blasto
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { DatabaseSync } from 'node:sqlite'
import { pathToFileURL } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto worker-'))
const seen = []

// Each path picks one reply. Paths under /busy fail until the third request.
function answer(request, body, response, port) {
  const earlier = seen.filter(({ url }) => url === request.url).length
  seen.push({ url: request.url, method: request.method, headers: request.headers, body })
  const send = (status, headers = {}, text = '') => response.writeHead(status, headers).end(text)
  if (request.url === '/moved') return send(302, { Location: '/away' })
  if (request.url === '/away') return send(307, { Location: `http://localhost:${port}/end` })
  if (request.url === '/loop') return send(302, { Location: '/loop' })
  if (request.url === '/file') return send(302, { Location: 'file:///etc/hosts' })
  if (request.url === '/photo') return send(200, {}, Buffer.from([0xff, 0, 0x10]))
  if (request.url === '/large') return send(200, {}, 'x'.repeat(4 * 1024 * 1024 + 1))
  if (request.url === '/missing') return send(404, { 'X-Shop': ['a', 'b'] }, 'no "tea"')
  if (request.url.startsWith('/busy') && earlier < 2) return send(503, { 'Retry-After': '0' })
  if (request.url === '/slow') return setTimeout(() => send(200), 3000).unref()
  if (request.url === '/broken' && !earlier) return response.destroy()
  send(200, {}, 'here')
}

const calls = port => {
  const at = path => `"http://127.0.0.1:${port}${path}"`
  const secrets = 'bearerEnv: "CAFE_TOKEN", headersEnv: { "X-Api-Key": "CAFE_KEY" }'
  const parts = '[{"name":"note","value":"Tea"},{"name":"photo","filename":"a.png","base64":"/wAQ"}]'
  const stock = [
    { sql: 'INSERT INTO stock VALUES (?, ?)', params: ['Tea', 5] },
    { sql: 'UPDATE stock SET cups = cups - 1' },
  ]
  const broken = [...stock.slice(1), { sql: 'INSERT INTO stock VALUES (?, 1)', params: ['Tea'] }]
  const text = value => `'${JSON.stringify(value)}'`
  return {
    moved: `get(${at('/moved')})`,
    follow: `getFull(${at('/moved')}, { followRedirects: true, ${secrets} })`,
    once: `get(${at('/moved')}, { maxRedirects: 1 })`,
    loop: `get(${at('/loop')}, { followRedirects: true })`,
    file: `get(${at('/file')}, { followRedirects: true })`,
    switch: `postFull(${at('/moved')}, "Tea", { followRedirects: true })`,
    missing: `getFull(${at('/missing')})`,
    photo: `getBytes(${at('/photo')})`,
    large: `getBytes(${at('/large')})`,
    upload: `requestBytes("PUT", ${at('/upload')}, "/wAQ")`,
    form: `postForm(${at('/form')}, '{"item":"Mint tea","count":2}')`,
    parts: `postMultipart(${at('/parts')}, '${parts}')`,
    json: `postJson(${at('/json')}, "{}")`,
    busy: `post(${at('/busy')}, "{}", { maxRetries: 2, retryDelayMs: 20000, idempotencyKey: "order-7" })`,
    tired: `getFull(${at('/busy-again')}, { maxRetries: 1 })`,
    broken: `get(${at('/broken')}, { maxRetries: 1, retryDelayMs: 1 })`,
    slow: `get(${at('/slow')}, { timeoutMs: 200 })`,
    kinds: 'queryOne("SELECT * FROM kinds")',
    saved: `transaction(${text(stock)})`,
    undone: `transaction(${text(broken)})`,
    ended: `transaction('[{"sql":"-- done\\\\nCOMMIT"}]')`,
    nested: `transaction('[{"sql":"SELECT ?","params":[[1]]}]')`,
    empty: "transaction('[]')",
    stock: 'query("SELECT * FROM stock")',
  }
}

// The parts of a D1 binding that the Worker uses. A batch is one transaction.
function d1(database) {
  const prepare = sql => ({
    bind: (...values) => {
      const statement = database.prepare(sql)
      // D1 returns a BLOB as an array of bytes.
      const plain = row => Object.fromEntries(Object.entries(row).map(
        ([name, value]) => [name, value instanceof Uint8Array ? [...value] : value]))
      return {
        run: async () => ({ meta: { changes: Number(statement.run(...values).changes) } }),
        all: async () => ({ results: statement.all(...values).map(plain) }),
        first: async () => {
          const row = statement.get(...values)
          return row ? plain(row) : null
        },
      }
    },
  })
  const batch = async statements => {
    database.exec('BEGIN')
    try {
      const results = []
      for (const statement of statements) results.push(await statement.run())
      database.exec('COMMIT')
      return results
    } catch (error) {
      database.exec('ROLLBACK')
      throw error
    }
  }
  return { prepare, batch }
}

const server = createServer(async (request, response) => {
  const chunks = []
  for await (const chunk of request) chunks.push(chunk)
  answer(request, Buffer.concat(chunks), response, server.address().port)
})

try {
  await new Promise(ready => server.listen(0, '127.0.0.1', ready))
  const { port } = server.address()
  const names = {
    http: ['get', 'post', 'getFull', 'postFull', 'getBytes', 'requestBytes', 'postForm', 'postMultipart', 'postJson'],
    sql: ['query', 'queryOne', 'transaction'],
  }
  let source = Object.entries(names)
    .map(([name, list]) => `import { ${list.join(', ')} } from "blasto:${name}";\n`).join('')
  for (const [name, call] of Object.entries(calls(port))) {
    source += `@GET("/${name}", "reply") function ${name}Reply(): string {
      if (const reply = ${call}) { return reply; } else (const reason) { return "failed " + reason; }
    }\n`
  }
  writeFileSync(join(cwd, 'main.blasto'), source + 'function main(): void {}')
  execFileSync(cli, ['build', 'main.blasto', '--emit=worker', '--release', '-o', 'worker'], { cwd })
  // Node loads the module here. Cloudflare does the same for its import.
  const wasm = join(cwd, 'worker', 'program.wasm')
  const script = readFileSync(join(cwd, 'worker', 'worker.mjs'), 'utf8').replace(
    "import program from './program.wasm'",
    `import { readFileSync } from 'node:fs'
const program = new WebAssembly.Module(readFileSync(${JSON.stringify(wasm)}))`,
  )
  writeFileSync(join(cwd, 'local.mjs'), script)
  const worker = await import(pathToFileURL(join(cwd, 'local.mjs')))

  const database = new DatabaseSync(':memory:')
  database.exec(`CREATE TABLE stock (name TEXT PRIMARY KEY, cups INTEGER);
    CREATE TABLE kinds (absent TEXT, price REAL, ready BOOLEAN, photo BLOB, saved TIMESTAMP);
    INSERT INTO kinds VALUES (NULL, 2.5, 1, x'ff0010', '2026-12-23 09:30:00')`)
  const env = { CAFE_TOKEN: 'sample-token', CAFE_KEY: 'sample-key', DB: d1(database) }
  const call = async name => {
    const response = await worker.default.fetch(new Request(`http://worker.test/${name}`), env)
    const { reply } = await response.json()
    assert.equal(response.status, 200, name)
    return reply
  }
  const last = url => seen.findLast(request => request.url === url)

  assert.equal(await call('moved'), 'failed HTTP 302')
  const followed = JSON.parse(await call('follow'))
  assert.equal(followed.status, 200)
  assert.equal(followed.body, 'here')
  assert.equal(followed.url, `http://localhost:${port}/end`)
  assert.equal(last('/away').headers.authorization, 'Bearer sample-token')
  assert.equal(last('/away').headers['x-api-key'], 'sample-key')
  // `localhost` and `127.0.0.1` are different sites, so the secret stays home.
  assert.equal(last('/end').headers.authorization, undefined)
  assert.equal(last('/end').headers['x-api-key'], undefined)
  for (const name of ['once', 'loop']) assert.equal(await call(name), 'failed too many redirects')
  assert.equal(await call('file'), 'failed a redirect leads to an address that is not safe to open')
  await call('switch')
  assert.equal(last('/moved').method, 'POST')
  assert.equal(last('/end').method, 'GET')
  assert.equal(last('/end').headers['content-type'], undefined)

  const missing = JSON.parse(await call('missing'))
  assert.deepEqual(
    [missing.status, missing.headers['x-shop'], missing.body, missing.bodyBase64],
    [404, 'a, b', 'no "tea"', ''],
  )
  assert.equal(await call('photo'), '/wAQ')
  assert.equal(await call('large'), 'failed the reply exceeds 4 MiB')
  assert.equal(JSON.parse(await call('upload')).bodyBase64, 'aGVyZQ==')
  assert.deepEqual([...last('/upload').body], [0xff, 0, 0x10])
  await call('form')
  assert.equal(last('/form').body.toString(), 'item=Mint+tea&count=2')
  await call('parts')
  assert.match(last('/parts').headers['content-type'], /^multipart\/form-data; boundary=/)
  assert.ok(last('/parts').body.includes(Buffer.from([0xff, 0, 0x10])))
  assert.equal(await call('json'), 'failed the reply is not JSON')

  // A usual wait here is 20 seconds, so Retry-After explains a quick answer.
  const start = Date.now()
  assert.equal(await call('busy'), 'here')
  assert.ok(Date.now() - start < 10000)
  const keys = seen.filter(({ url }) => url === '/busy').map(r => r.headers['idempotency-key'])
  assert.deepEqual(keys, ['order-7', 'order-7', 'order-7'])
  assert.equal(JSON.parse(await call('tired')).status, 503)
  assert.equal(await call('broken'), 'here')
  assert.equal(await call('slow'), 'failed request timed out')

  // D1 has no true or false, so a BOOLEAN column stays a number here.
  assert.deepEqual(JSON.parse(await call('kinds')), {
    absent: null, price: 2.5, ready: 1, photo: '/wAQ', saved: '2026-12-23 09:30:00',
  })
  const stock = '[{"name":"Tea","cups":4}]'
  assert.equal(await call('saved'), '[1,1]')
  assert.equal(await call('stock'), stock)
  assert.equal(await call('undone'), 'failed the change breaks a rule of the table')
  assert.equal(await call('ended'),
    'failed leave out BEGIN, COMMIT and ROLLBACK. transaction adds them for you')
  assert.equal(await call('nested'),
    'failed write the values as a JSON array of text, numbers, true, false or null')
  assert.equal(await call('empty'),
    'failed write the statements as a JSON array of objects with sql and params')
  assert.equal(await call('stock'), stock)
  console.log('Worker HTTP and SQL calls passed')
} finally {
  server.closeAllConnections()
  server.close()
  rmSync(cwd, { recursive: true, force: true })
}
