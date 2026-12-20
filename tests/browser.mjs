// Build real browser bundles and call them in Node. No browser globals, server or network required.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto browser-'))
const file = join(cwd, 'shop.blasto')
const originalFetch = globalThis.fetch
const noNetwork = () => assert.fail('Loading a compiled module or calling a helper must not use fetch')
const source = `// Source marker: shop-example
function extra(guests: u8): u8 { return guests + 1; }
function seating(guests: u8): u8 { return extra(guests); }
function main(guests: u8): void { console.log(seating(guests)); }`

function run(args, expected = 0) {
  const result = spawnSync(cli, args, { cwd, encoding: 'utf8', timeout: 30000 })
  assert.equal(result.status, expected, [args.join(' '), result.error, result.stderr, result.stdout].join('\n'))
  return result.stdout
}

const flags = name => ['--emit=browser', '--function', name]
let number = 0
async function build(name, code, options = []) {
  const dir = join(cwd, 'bundle ' + number++)
  writeFileSync(file, code)
  run(['build', file, ...flags(name), ...options, '--release', '-o', dir])
  assert.deepEqual(readdirSync(dir).sort(), ['blasto.mjs', 'program.wasm'])
  const js = join(dir, 'blasto.mjs')
  const bytes = readFileSync(join(dir, 'program.wasm'))
  for (const artifact of [bytes, readFileSync(js)]) {
    assert.ok(!artifact.includes('shop-example') && !artifact.includes('function main('))
  }
  const program = new WebAssembly.Module(bytes)
  const { Blasto } = await import(pathToFileURL(js).href)
  const api = await Blasto.load(program)
  assert.deepEqual(Object.keys(api), [name])
  return { api, program, Blasto, bytes, dir }
}

try {
  globalThis.fetch = noNetwork
  const { api: shop, Blasto, bytes, program, dir } = await build('seating', source)
  const sections = WebAssembly.Module.customSections(program, 'blasto.browser.v1')
  assert.equal(sections.length, 1)
  assert.equal(new TextDecoder().decode(sections[0]), JSON.stringify({ name: 'seating', params: ['u8'], result: 'u8' }))
  assert.equal(shop.main, undefined)
  assert.equal(shop.extra, undefined)
  assert.equal(shop.seating(5), 6)
  for (const guests of [0, 5, 254]) {
    assert.equal(run(['run', file, '--', String(guests)]).trim(), String(shop.seating(guests)))
  }
  for (const args of [[], [5, 6], ['5'], [5n], [true], [null], [NaN], [Infinity], [4.5], [-1], [256]]) {
    assert.throws(() => shop.seating(...args))
  }
  assert.throws(() => shop.seating(255)) // Valid input, but adding one overflows u8.
  assert.equal(shop.seating(2), 3)

  // Resolve the file next to the generated JavaScript, even in a path with spaces.
  const sibling = pathToFileURL(join(dir, 'program.wasm'))
  for (const args of [[], ['/shop.wasm'], [sibling]]) {
    const urls = []
    globalThis.fetch = async (input, options) => {
      const request = new Request(input, options)
      assert.equal(request.mode, 'same-origin')
      assert.equal(request.redirect, 'error')
      urls.push(request.url)
      return new Response(bytes, { headers: { 'Content-Type': 'application/wasm' } })
    }
    const loaded = await Blasto.load(...args)
    assert.equal(loaded.seating(4), 5)
    assert.deepEqual(urls, [new URL(args[0] ?? sibling, sibling).href])
  }
  globalThis.fetch = async () => new Response(null, { status: 404 })
  await assert.rejects(Blasto.load(), /404/)
  globalThis.fetch = noNetwork
  for (const invalid of [null, '', bytes, 'data:text/plain,code', 'https://example.test/shop.wasm', 'https://user@example.test/demo.wasm']) {
    await assert.rejects(Blasto.load(invalid), TypeError)
  }

  // The original entry point would trap. Calling the selected helper must never run it.
  const yes = await build('open', `function open(flag: boolean): boolean { return flag; }
function fail(n: u32): u32 { return 1 / n; }
function main(): void { console.log(fail(0)); }`)
  assert.equal(yes.api.open(false), false)
  assert.equal(yes.api.open(true), true)
  for (const value of [0, 'false', 1, null]) assert.throws(() => yes.api.open(value))
  await assert.rejects(Blasto.load(yes.program))
  await assert.rejects(Blasto.load(new WebAssembly.Module(Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0))))

  for (const [type, min, max] of [
    ['u16', 0, 65535], ['u32', 0, 4294967295], ['i8', -128, 127],
    ['i16', -32768, 32767], ['i32', -2147483648, 2147483647],
    ['u64', 0n, 18446744073709551615n], ['i64', -9223372036854775808n, 9223372036854775807n],
  ]) {
    const { api } = await build('echo', `function echo(n: ${type}): ${type} { return n; } function main(): void {}`)
    const one = typeof max === 'bigint' ? 1n : 1
    assert.equal(api.echo(min), min)
    assert.equal(api.echo(max), max)
    for (const bad of [min - one, max + one, one === 1n ? 1 : 1n, '1']) assert.throws(() => api.echo(bad))
  }

  const { api: greeting } = await build('hello', 'function hello(): string { return "Welcome!"; } function main(): void {}')
  assert.equal(greeting.hello(), 'Welcome!')
  assert.throws(() => greeting.hello(0))

  const { api: text } = await build('label', `function label(name: string, show: boolean): string {
    return show ? name : "";
  }
  function main(): void {}`)
  const full = '🪑'.repeat(1024)
  for (const value of ['', 'Tea & Cake', '\uFEFFZoë\r\n東京\n', full]) assert.equal(text.label(value, true), value)
  for (const value of [null, 1, 'a\0b', '\uD800', '\uDC00', full + '!']) assert.throws(() => text.label(value, true))
  assert.equal(text.label('Tea', false), '')

  // The same helper works in JavaScript, a CGI response and a Worker's WASI module.
  const label = `function tickets(n: u8): string {
    const shop = "Tea & Cake";
    const many = n > 1;
    return html.template("<p>{{ shop }} / {{ n }} ticket{% if many %}s{% endif %}</p>");
  }
  function main(): void {}`
  const { api: desk } = await build('tickets', label)
  writeFileSync(file, '@GET("/tickets", "label")\n' + label)
  const cgi = join(cwd, 'desk.cgi' + (process.platform === 'win32' ? '.exe' : ''))
  run(['build', file, '--emit=cgi', '-o', cgi])
  run(['build', file, '--emit=worker', '-o', 'worker'])
  const wasi = new URL('./wasi.mjs', import.meta.url)
  for (const [n, expected] of [[1, '<p>Tea &amp; Cake / 1 ticket</p>'], [2, '<p>Tea &amp; Cake / 2 tickets</p>']]) {
    assert.equal(desk.tickets(n), expected)
    const reply = spawnSync(cgi, [], {
      env: { REQUEST_METHOD: 'GET', PATH_INFO: '/tickets', QUERY_STRING: 'n=' + n },
      encoding: 'utf8', timeout: 5000,
    })
    assert.equal(reply.status, 0, reply.stderr)
    assert.deepEqual(JSON.parse(reply.stdout.split('\r\n\r\n')[1]), { label: expected })
    const worker = spawnSync(process.execPath, [fileURLToPath(wasi), 'worker/program.wasm', '0', String(n)],
      { cwd, encoding: 'utf8', timeout: 5000 })
    assert.equal(worker.status, 0, worker.stderr)
    assert.equal(worker.stdout, expected + '\n')
  }

  const { api: page } = await build('repeat', `function repeat(line: string, extra: boolean): string {
    let output = line;
    for (let i = 0; i < 8; i++) { output = [output, output].join(""); }
    return extra ? [output, "!"].join("") : output;
  }
  function main(): void {}`)
  assert.equal(page.repeat(full, false), full.repeat(256))
  assert.throws(() => page.repeat(full, true))
  assert.equal(page.repeat('', true), '!')

  const many = n => `function total(${Array.from({ length: n }, (_, i) => 'v' + i + ': u8').join(', ')}): u8 { return v0 + v31; } function main(): void {}`
  const { api } = await build('total', many(32))
  assert.equal(api.total(...Array.from({ length: 32 }, (_, i) => i + 1)), 33)

  const grouped = source.replaceAll('extra(', 'guest.extra(')
  const wrapper = await build('seating', grouped)
  assert.equal(wrapper.api.seating(2), 3)
  // A constant result makes the bound test independent of arithmetic overflow.
  const shared = `function privateValue(): string { return "shop-example-private"; }
@GET("/staff") function staff(): string { return privateValue(); }
@GET("/value", "value", guests <= 5)
function value(guests: u32): u32 { return 7; }
test(privateValue() === "shop-example-test");
function main(): void { console.log("shop-example-main"); }`
  const { api: publicApi } = await build('value', shared, ['--public-get'])
  assert.equal(readFileSync(file, 'utf8'), shared)
  assert.equal(publicApi.value(5), 7)
  assert.throws(() => publicApi.value(6))
  assert.throws(() => publicApi.value())
  assert.equal(publicApi.value(0), 7)

  const rejected = join(cwd, 'rejected')
  for (const [code, options] of [
    [shared, flags('value')],
    [shared, [...flags('privateValue'), '--public-get']],
    [shared, [...flags('staff'), '--public-get']],
    [shared, ['--public-get']],
    [shared.replace('return 7;', 'return false;'), [...flags('value'), '--public-get']],
    [shared.replace('console.log("shop-example-main");', 'console.log(value(false));'), [...flags('value'), '--public-get']],
    [grouped, flags('guest.extra')],
    [source, ['--emit=browser']], [source, ['--function', 'seating']],
    [source, [...flags('seating'), '--function', 'extra']],
    [source, [...flags('seating'), '--emit=rust']],
    [source, [...flags('seating'), '--target', 'x86_64-unknown-linux-gnu']],
    [source, flags('missing')], [source, flags('main')],
    [source.replace('function seating(guests: u8): u8 { return extra(guests); }', 'function seating(guests: u8): void { console.log(extra(guests)); }'), flags('seating')],
    [source.replaceAll('seating', 'then'), flags('then')],
    [source.replace('function extra', '@GET("/extra") function extra'), flags('seating')],
    [source.split('function main')[0], flags('seating')],
    [source.replace('console.log(seating(guests));', 'console.log(seating(false));'), flags('seating')],
    [many(33), flags('total')],
  ]) {
    writeFileSync(file, code)
    run(['build', file, ...options, '-o', rejected], 1)
    assert.equal(existsSync(rejected), false)
    assert.equal(readFileSync(file, 'utf8'), code)
  }
  writeFileSync(file, source)
  run(['build', file, ...flags('seating'), '-o', '--release'], 1)
  run(['build', file, ...flags('seating'), '-o', 'first', '-o', 'second'], 1)
  for (const path of ['--release', 'first', 'second']) assert.equal(existsSync(join(cwd, path)), false)
  const snapshot = () => readdirSync(dir).sort().map(name => [name, readFileSync(join(dir, name))])
  const before = snapshot()
  run(['build', file, ...flags('extra'), '-o', dir], 1)
  assert.deepEqual(snapshot(), before)
  console.log('Browser bundles match native results. Types, limits, loading and failure recovery passed.')
} finally {
  globalThis.fetch = originalFetch
  rmSync(cwd, { recursive: true, force: true })
}
