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
async function build(name, code, options = ['--release']) {
  const dir = join(cwd, 'bundle ' + number++)
  writeFileSync(file, code)
  run(['build', file, ...flags(name), ...options, '-o', dir])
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

  // The selected export needs the imported record decoder and predicate.
  // A separate public helper and the entry's other code must stay out.
  writeFileSync(join(cwd, 'prices.blasto'), `
export interface Price { cents: u32; }
export function affordable(p: Price): boolean { return p.cents <= 125; }
export function note(): string { return "unused-price-note"; }`)
  const lookup = `import { Price, affordable } from "./prices.blasto";
export function latest(saved: string): string {
    if (const prices: Price[] = JSON.parse(saved)) {
        if (const price = prices.findLast(affordable)) {
            return price.cents.toString();
        } else { return "missing"; }
    } else { return "invalid"; }
}
function main(): void { console.log("shop-example-main"); }`
  for (const options of [[], ['--release']]) {
    const { api, bytes } = await build('latest', lookup, options)
    assert.ok(!bytes.includes('unused-price-note'))
    assert.equal(api.latest('[{"cents":100},{"cents":0},{"cents":500}]'), '0')
    assert.equal(api.latest('[{"cents":200}]'), 'missing')
    assert.equal(api.latest('[{}]'), 'invalid')
    assert.equal(api.latest('[{"cents":125}]'), '125')
  }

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
  const label = `@GET("/tickets", "label")
  export function tickets(n: u8): string {
    const shop = "Tea & Cake";
    const many = n > 1;
    return html.template("<p>{{ shop }} / {{ n }} ticket{% if many %}s{% endif %}</p>");
  }
  function main(): void {}`
  const { api: desk } = await build('tickets', label)
  assert.equal(readFileSync(file, 'utf8'), label)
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

  // A browser and a Worker both expose the same bounded preview.
  const preview = `@GET("/preview", "items", limit <= 3)
  export function preview(limit: u32): string {
    return ["Milk", "Bread", "Tea"].slice(0, limit).join(", ");
  }
  function main(): void {}`
  // Check the same bad helper before any target can save an artifact.
  const output = join(cwd, 'bad-preview')
  const last = preview.replace('.join(", ")', '.at(-1) ?? "Empty"')
  for (const [code, problem, help] of [
    [preview.replace('0, limit', '-1, limit'), /negative/, /#slice-positions/],
    [preview.replace('0, limit', '0'), /two positions/, /#slice-positions/],
    [preview.replace('0, limit', '0, false'), /u32/, /#slice-positions/],
    [last.replace(' ?? "Empty"', ''), /missing .*at/, /#missing-item/],
  ]) {
    writeFileSync(file, code)
    for (const target of [[], ['--target', 'wasm32-wasip1'], flags('preview'), ['--emit=worker']]) {
      const args = ['build', file, '--release', ...target, '-o', output]
      const result = spawnSync(cli, args, { cwd, encoding: 'utf8', timeout: 30000 })
      assert.equal(result.status, 1, result.stderr)
      assert.match(result.stderr, /shop\.blasto:3:\d+:/)
      assert.match(result.stderr, problem)
      assert.match(result.stderr, help)
      assert.equal(existsSync(output), false)
      assert.equal(readFileSync(file, 'utf8'), code)
    }
  }
  // A zero limit is a valid empty selection. Bad inputs still fail at the boundary.
  for (const [code, dir, expected] of [
    [preview, 'preview-worker', ['', 'Milk', 'Milk, Bread', 'Milk, Bread, Tea']],
    [last, 'last-worker', ['Empty', 'Milk', 'Bread', 'Tea']],
  ]) {
    const { api } = await build('preview', code)
    run(['build', file, '--release', '--emit=worker', '-o', dir])
    const workerPreview = args => spawnSync(process.execPath,
      ['--no-warnings', fileURLToPath(wasi), join(dir, 'program.wasm'), '0', ...args.map(String)],
      { cwd, encoding: 'utf8', timeout: 5000 })
    for (const args of [[], [-1], [1.5], [4]]) {
      assert.throws(() => api.preview(...args))
      const result = workerPreview(args)
      assert.equal(result.status, 2, result.stderr)
      assert.equal(result.stdout, '')
    }
    for (const [limit, items] of expected.entries()) {
      assert.equal(api.preview(limit), items)
      const result = workerPreview([limit])
      assert.equal(result.status, 0, result.stderr)
      assert.equal(result.stdout, items + '\n')
    }
  }

  // Follow forward references, but keep unrelated declarations and HTTP metadata
  // out of both artifacts, even without release optimizations.
  const shared = `@GET("/class-seats", "chairsLeft", guests <= 5)
  export function remaining(seats: u8, guests: u8): u8 { return available(seats, guests); }
  interface StaffRecord { internalNote: string; }
  @GET("/staff-only")
  function staffNote(): string {
    const staff: StaffRecord = { internalNote: "staff-message" };
    return JSON.stringify(staff);
  }
  export function available(seats: u8, n: u8): u8 {
    const count = attendance(n);
    return seats - count.guests;
  }
  function deskNote(): string { return "desk-message"; }
  test(deskNote() === "desk-message");
  test("test-marker".length === 11);
  export interface Count { guests: u8; }
  export function attendance(n: u8): Count { return { guests: n }; }
  export function otherPage(): string { return "unused-message"; }
  function main(): void { console.log("main-marker"); }`
  for (const release of [false, true]) {
    const room = await build('remaining', shared, release ? ['--release'] : [])
    assert.equal(room.api.remaining(5, 2), 3)
    assert.equal(room.api.remaining(9, 5), 4)
    // Subtracting six would succeed, so only the named bound can reject it.
    assert.throws(() => room.api.remaining(9, 6), /argument 2 exceeds 5/)
    assert.equal(room.api.remaining(9, 0), 9)
    // Direct WASI calls skip the JavaScript adapter. The module checks too.
    const raw = guests => spawnSync(process.execPath,
      [fileURLToPath(wasi), join(room.dir, 'program.wasm'), '9', String(guests)],
      { encoding: 'utf8', timeout: 5000 })
    assert.equal(raw(5).stdout, '4\n')
    const over = raw(6)
    assert.equal(over.status, 1, over.stderr)
    assert.equal(over.stdout, '')
    if (release) {
      const wider = await build('remaining', shared.replace('guests <= 5', 'guests <= 6'))
      assert.equal(wider.api.remaining(9, 6), 3)
      await assert.rejects(wider.Blasto.load(room.program), /signature/)
      const reserved = await build('remaining', shared.replace('guests <= 5', 'guests <= 5 && guests >= 1'))
      assert.throws(() => reserved.api.remaining(9, 0), /argument 2 is below 1/)
      assert.equal(reserved.api.remaining(9, 1), 8)
      await assert.rejects(reserved.Blasto.load(room.program), /signature/)
      await assert.rejects(room.Blasto.load(reserved.program), /signature/)
    }
    for (const artifact of [room.bytes, readFileSync(join(room.dir, 'blasto.mjs'))]) {
      for (const marker of ['/class-seats', 'chairsLeft', '/staff-only', 'staffNote', 'staff-message',
        'StaffRecord', 'internalNote', 'deskNote', 'desk-message', 'test-marker', 'otherPage', 'unused-message', 'main-marker']) {
        assert.ok(!artifact.includes(marker), `Browser artifact contains ${marker}`)
      }
    }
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
  const standalone = `function privateValue(): string { return "shop-example-private"; }
@GET("/staff") function staff(): string { return privateValue(); }
@GET("/value", "value", guests <= 5)
function value(guests: u32): u32 { return 7; }
test(privateValue() === "shop-example-test");
function main(): void { console.log("shop-example-main"); }`
  const { api: publicApi } = await build('value', standalone, ['--public-get', '--release'])
  assert.equal(readFileSync(file, 'utf8'), standalone)
  assert.equal(publicApi.value(5), 7)
  assert.throws(() => publicApi.value(6))
  assert.throws(() => publicApi.value())
  assert.equal(publicApi.value(0), 7)

  const rejected = join(cwd, 'rejected')
  for (const [code, options] of [
    [standalone, flags('value')],
    [standalone, [...flags('privateValue'), '--public-get']],
    [standalone, [...flags('staff'), '--public-get']],
    [standalone, ['--public-get']],
    [standalone.replace('return 7;', 'return false;'), [...flags('value'), '--public-get']],
    [standalone.replace('console.log("shop-example-main");', 'console.log(value(false));'), [...flags('value'), '--public-get']],
    [grouped, flags('guest.extra')],
    [source, ['--emit=browser']], [source, ['--function', 'seating']],
    [source, [...flags('seating'), '--function', 'extra']],
    [source, [...flags('seating'), '--emit=rust']],
    [source, [...flags('seating'), '--target', 'x86_64-unknown-linux-gnu']],
    [source, flags('missing')], [source, flags('main')],
    [source.replace('function seating(guests: u8): u8 { return extra(guests); }', 'function seating(guests: u8): void { console.log(extra(guests)); }'), flags('seating')],
    [source.replaceAll('seating', 'then'), flags('then')],
    [source.replace('function extra', '@GET("/extra") function extra'), flags('seating')],
    [shared, [...flags('staffNote'), '--public-get']],
    [shared, [...flags('deskNote'), '--public-get']],
    [shared, flags('staffNote')], [shared, flags('deskNote')],
    [shared.replace('export function attendance', 'function attendance'), flags('remaining')],
    [shared.replace('export interface Count', 'interface Count'), flags('remaining')],
    [shared.replace('return "desk-message"', 'return false'), flags('remaining')],
    [source.replace('function extra', 'export function extra'), flags('seating')],
    [source.replace('function seating', 'export function seating'), flags('seating')],
    ['export function announce(): void { console.log("staff"); } function main(): void {}', flags('announce')],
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
