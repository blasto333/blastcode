// Offline integration test for the recorded reply. Run after installing wasm32-wasip1.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { closeSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const cli = resolve(process.argv[2])
const source = readFileSync(new URL('../examples/repair/price.blasto', import.meta.url), 'utf8')
const recorded = readFileSync(new URL('../examples/repair/reply.json', import.meta.url), 'utf8')
const patch = JSON.parse(recorded)
const revision = text => createHash('sha256').update(text).digest('hex')
const cwd = mkdtempSync(join(tmpdir(), 'blasto repair-'))

function run(command, text, { reply, target, fails = false, coverage = false, doc = false, helper = 'due' } = {}) {
  const args = [command, 'price.blasto', '--json']
  if (command === 'replay' || command === 'generate') args.push('--function', helper)
  if (target) args.push('--target', target)
  if (coverage) args.push('--coverage', '--release')
  if (doc) args.push('--doc')
  const inputs = { 'price.blasto': text }
  if (reply !== undefined) {
    args.push('--reply', 'reply.json')
    inputs['reply.json'] = reply
  }
  for (const [file, data] of Object.entries(inputs)) writeFileSync(join(cwd, file), data)

  // Capture stdout separately so extra diagnostics cannot pass as a JSON response.
  const output = join(cwd, 'output.json')
  const fd = openSync(output, 'w')
  try {
    const result = spawnSync(cli, args, { cwd, stdio: ['ignore', fd, 'inherit'], timeout: 60000 })
    if (result.error) throw result.error
    for (const [file, data] of Object.entries(inputs)) {
      assert.equal(readFileSync(join(cwd, file), 'utf8'), data, command + ' changed ' + file)
    }
    const stdout = readFileSync(output, 'utf8')
    assert.ok(fails ? result.status > 0 : result.status === 0, args.join(' ') + '\n' + stdout)
    const json = JSON.parse(stdout)
    if (fails || command === 'test' || reply !== undefined) assert.equal(json.ok, !fails, stdout)
    return json
  } finally {
    closeSync(fd)
  }
}

try {
  const baseline = run('test', source, { fails: true })
  const line = source.split('\n').indexOf('test due(101, 50) == 50') + 1
  assert.equal(baseline.tests, 5)
  assert.deepEqual(baseline.failures, [{ line, expr: 'due(101, 50)', got: '51', want: '50' }])

  const request = run('replay', source)
  assert.equal(request.schema, 1)
  assert.equal(request.id, 'due.body')
  assert.equal(request.rev, revision(source))
  assert.equal(request.signature, 'fn due(cents: u32, pct: u8) -> u32 !pure')
  assert.equal(request.expression, 'cents - checked_u32((u64(cents) * u64(pct)) / 100)')
  assert.deepEqual(request.failure, baseline.failures[0])
  assert.equal(run('replay', source, { reply: recorded }).tests, baseline.tests)

  // Decimal text is for programs. Suggested edits keep numeric-only casts,
  // even after the replacement is parsed again in the original program.
  for (const command of ['replay', 'fix', 'generate']) {
    const body = command === 'generate' ? '?body' : '1'
    const program = 'fn due(s:str) -> u8 !pure { ' + body + ' } test due("2") == 2 fn main() {}'
    for (const replace of ['u8(s)', 'checked_u8("2")']) {
      const reply = JSON.stringify({ id: 'due.body', rev: revision(program), replace })
      assert.equal(run(command, program, { reply, fails: true }).code, 'compile')
    }
  }

  const decimals = []
  for (const bits of [8, 16, 32, 64]) {
    for (const signed of [true, false]) {
      const type = (signed ? 'i' : 'u') + bits
      const parse = 'parse_' + type
      const end = 1n << BigInt(bits - Number(signed))
      const min = signed ? -end : 0n
      decimals.push('fn ' + parse + '(s:str) -> ' + type + ' !pure { if let n = ' + type + '(s) { n } else { 77 } }')
      for (const n of [min - 1n, min, 0n, end - 1n, end]) {
        decimals.push('test ' + parse + '("' + n + '") == ' + (n >= min && n < end ? n : 77n))
      }
    }
  }
  for (const input of ['s', 'text.trim(s)']) {
    const program = decimals.join('\n').replaceAll('(s) { n }', '(' + input + ') { n }') + '\nfn main() {}'
    for (const target of [undefined, 'wasm32-wasip1']) {
      assert.equal(run('test', program, { target, coverage: true }).tests, 40)
    }
  }

  // A documentation example changes the file revision but never the repair evidence.
  const documented = source.replace(/^\/\/ This example.*$/m, '/// test due(1234, 0) == 0')
  assert.deepEqual(run('replay', documented), { ...request, rev: revision(documented) })

  // A changed comment also invalidates a previously valid proposal.
  const stale = run('replay', source + '// edited\n', { reply: recorded, fails: true })
  assert.equal(stale.code, 'stale')
  for (const loop of ['for i in 0..n {}', 'for i in 0..=n {}', 'for i in [n] { break; }', 'while false {}']) {
    const withLoop = source + '\nfn other(n:u32)->u32 { ' + loop + ' n }\n'
    assert.equal(run('replay', withLoop, { fails: true }).code, 'scope')
  }
  const withRecord = 'record Product { price: u32 }\n' + source
  assert.equal(run('replay', withRecord, { fails: true }).code, 'scope')
  assert.equal(run('generate', withRecord.replace(request.expression, '?body'), { fails: true }).code, 'scope')
  assert.equal(run('replay', source, { reply: '{', fails: true }).code, 'reply')
  const duplicate = recorded.replace('{', '{"id":"other.body",')
  assert.equal(run('replay', source, { reply: duplicate, fails: true }).code, 'reply')
  const changedOracle = 'fn due()->u8 !pure {1} test 2 == due() fn main(){}'
  const changedReply = JSON.stringify({ id: 'due.body', rev: revision(changedOracle), replace: '2' })
  assert.equal(run('replay', changedOracle, { reply: changedReply, fails: true }).code, 'regression')
  for (const [code, change] of [
    ['scope', { id: 'main.body' }],
    ['reply', { tests: [] }],
    ['expression', { replace: 'let extra = 0; ' + patch.replace }],
    ['expression', { replace: 'for i in 0..cents {} ' + patch.replace }],
    ['expression', { replace: patch.replace + ' } test 1 == 1 fn extra() -> u32 { 0' }],
    ['expression', { replace: patch.replace + ' 0' }],
    ['expression', { replace: 'due(cents, pct)' }],
    ['regression', { replace: '0' }],
    ['regression', { replace: '50' }], // Solves the reported example but breaks other prices.
    ['runtime', { replace: 'cents * (100 - u32(pct)) / 100' }], // Overflows on 4 billion.
  ]) {
    const reply = JSON.stringify({ ...patch, ...change })
    assert.equal(run('replay', source, { reply, fails: true }).code, code, reply)
  }

  const fixed = source.replace(request.expression, patch.replace)
  assert.equal(run('replay', fixed, { fails: true }).code, 'no_failure')

  // Use the complement of the rounded-up discount as an independent integer oracle.
  const cases = []
  for (const cents of [0n, 1n, 99n, 100n, 101n, 4294967295n]) {
    for (let pct = 0n; pct <= 100n; pct++) {
      const expected = cents - (cents * pct + 99n) / 100n
      cases.push(`test due(${cents}, ${pct}) == ${expected}`)
    }
  }
  const extended = source.replace(/^test .*$/gm, '') + '\n' + cases.join('\n') + '\n'
  const reply = JSON.stringify({ ...patch, rev: revision(extended) })
  // The static graph includes calls in skipped branches. Runtime coverage
  // must count only the two prices that were actually checked.
  const cart = [
    'fn positive(n:u32)->bool { n > 0 }',
    'fn missing(i:u32)->u32 { [0][i] }',
    '/// test subtotal() == 8',
    'fn subtotal()->u32 !pure {',
    '    let cart = [2, 4, 6];',
    '    let flags = [false, true, false];',
    '    let mut total = 0;',
    '    for i in 0..len(cart) {',
    '        let keep = !flags[i] && positive(cart[i]);',
    '        total = total + if keep { cart[i] } else { missing(0) };',
    '    }',
    '    total',
    '}',
    'fn display()->u32 { subtotal() }',
    'fn main() { print(display()) }',
    'test 8 == display()',
    'test false && missing(1) > 0 == false',
  ].join('\n')
  writeFileSync(join(cwd, 'cart.blasto'), cart)
  const affected = name => JSON.parse(execFileSync(cli,
    ['doc', 'cart.blasto', '--affected', name, '--json'], { cwd }))
  assert.deepEqual(affected('positive').callers, [
    { name: 'subtotal', line: 4 }, { name: 'display', line: 14 }, { name: 'main', line: 15 },
  ])
  assert.deepEqual(affected('positive').tests, [{ number: 1, line: 16 }])
  assert.deepEqual(affected('missing').tests, [{ number: 1, line: 16 }, { number: 2, line: 17 }])
  const totals = [
    '/// test invoice.total(1) == 7',
    'fn invoice.total(n:u32)->u32 !pure { cart.total(n) + 2 }',
    'fn cart.total(n:u32)->u32 !pure { n * 5 }',
    'fn total()->u32 { 1 }',
    'fn main() { print(invoice.total(2)) }',
    'test invoice.total(2) == 12',
    'test 5 == cart.total(1)',
    'test total() == 1'
  ].join('\n')
  writeFileSync(join(cwd, 'cart.blasto'), totals)
  const api = JSON.parse(execFileSync(cli, ['doc', 'cart.blasto', '--json'], { cwd }))
  assert.equal(api.functions[0].signature, 'fn invoice.total(n: u32) -> u32 !pure')
  const impact = affected('cart.total')
  assert.deepEqual(impact.callers, [{ name: 'invoice.total', line: 2 }, { name: 'main', line: 5 }])
  assert.deepEqual(impact.tests, [{ number: 1, line: 6 }, { number: 2, line: 7 }])
  // Adding and multiplying both give four. Only the rule catches the bug.
  const rule = [
    'fn total(price: u32, quantity: u32) -> u32 !pure { price + quantity }',
    'test total(2, 2) == 4',
    'test for price in 0..16 { total(price, 0) == 0 }',
    'fn main() {}'
  ].join('\n')
  const report = run('test', rule, { fails: true, coverage: true })
  assert.deepEqual(run('test', rule, { fails: true, coverage: true, target: 'wasm32-wasip1' }), report)
  assert.equal(report.tests, 17)
  assert.deepEqual(report.coverage.calls, { total: 17 })
  assert.deepEqual(report.failures, Array.from({ length: 15 }, (_, i) => ({
    line: 3, expr: `total(${i + 1}, 0)`, got: String(i + 1), want: '0'
  })))
  writeFileSync(join(cwd, 'cart.blasto'), rule)
  assert.deepEqual(affected('total').tests, Array.from({ length: 17 }, (_, i) =>
    ({ number: i + 1, line: i === 0 ? 2 : 3 })))

  const repair = (replace, fails = false) => run('replay', rule, {
    helper: 'total', fails, reply: JSON.stringify({ id: 'total.body', rev: revision(rule), replace })
  })
  // This reply passes the original example and every empty cart except the last.
  assert.equal(repair('price * quantity + price / 15', true).code, 'regression')
  const verified = repair('price * quantity')
  assert.deepEqual(verified.failure, report.failures[0])
  assert.equal(verified.tests, 17)
  assert.equal(verified.applied, false)

  // Compare the complete compact JSON, including escaped text and field order.
  const tea = { name: '"Tea"/☕\n', price: 4, sale: true }
  const pie = { name: 'Pie', price: 5, sale: false }
  const expected = value => JSON.stringify(value).replaceAll('/', '\\/').replaceAll('☕', '\\u2615')
  const products = [
    'record Product { name: str, price: u32, sale: bool }',
    'fn shop.total(label: str) -> u32 !pure {',
    '    let tea = Product(name: text.upper(label), price: 4, sale: true);',
    '    let pie = Product(sale: false, price: 5, name: "Pie");',
    '    let mut total = 0;',
    '    for item in [tea, pie] {',
    '        if item.sale && item.name == "TEA" { total = total + item.price; }',
    '    }',
    '    if tea.name == "TEA" { total } else { pie.price }',
    '}',
    'test shop.total("tea") == 4',
    'test shop.total("coffee") == 5',
    'fn menu(one: bool) -> str {',
    '    let tea = Product(sale: true, price: 4, name: ' + JSON.stringify(tea.name) + ');',
    '    let pie = Product(price: 5, name: "Pie", sale: false);',
    '    if one { json.encode(tea) } else { json.encode([tea, pie]) }',
    '}',
    'test menu(true) == ' + JSON.stringify(expected(tea)),
    'test menu(false) == ' + JSON.stringify(expected([tea, pie])),
    'fn main() {}'
  ].join('\n')
  // Each name fits in 512 KiB. The array exceeds 1 MiB once JSON syntax is included.
  const oversized = products + '\n' + [
    'fn bytes() -> i64 {',
    '    let mut name = "x";',
    '    for i in 0..19 { name = text.join([name, name]); }',
    '    let item = Product(name: name, price: 1, sale: false);',
    '    text.bytes(json.encode([item, item]))',
    '}',
    'test bytes() == 0'
  ].join('\n')
  for (const target of [undefined, 'wasm32-wasip1']) {
    const menu = run('test', products, { target, coverage: true })
    assert.deepEqual(menu.coverage.calls, { 'shop.total': 2, menu: 2 })
    const large = run('test', oversized, { target, coverage: true, fails: true })
    assert.equal(large.code, 'runtime')
    assert.match(large.message, /text result exceeds 1 MiB/)
    const calls = run('test', totals, { target, coverage: true }).coverage.calls
    assert.deepEqual(calls, { 'invoice.total': 1, 'cart.total': 2, total: 1 })
    const example = run('test', totals, { target, coverage: true, doc: true })
    assert.deepEqual(example.coverage.calls, { 'invoice.total': 1, 'cart.total': 1, total: 0 })

    const basket = run('test', cart, { target, coverage: true })
    assert.deepEqual(basket.coverage.calls, { positive: 2, missing: 1, subtotal: 1, display: 1 })
    assert.equal(run('test', cart, { target, doc: true }).tests, 1)
    const invalid = cart.replace('false && missing(1)', 'true && missing(1)')
    assert.equal(run('test', invalid, { target, fails: true }).code, 'runtime')
    const docs = [
      '/// Count seats.',
      '/// test seats(3, 1) == 4',
      'fn seats(a: u8, b: u8) -> u8 { a + b }',
      'test seats(1, 1) == 7',
      'fn main() { print(99) }'
    ].join('\n')
    const examples = run('test', docs, { target, coverage: true, doc: true })
    assert.equal(examples.tests, 1)
    assert.deepEqual(examples.coverage.calls, { seats: 1 })
    const mismatch = run('test', docs.replace('== 4', '== 5'), { target, doc: true, fails: true })
    assert.deepEqual(mismatch.failures, [{ line: 2, expr: 'seats(3, 1)', got: '4', want: '5' }])

    const result = run('test', fixed, { target })
    assert.equal(result.tests, baseline.tests)
    assert.deepEqual(result.failures, [])
    assert.equal(result.coverage, undefined)

    // Count a helper reached indirectly and on the right of a failing
    // assertion. Neither the untaken branch nor main should count.
    const program = [
      'fn message(ok: bool) -> str { if ok { yes() } else { no() } }',
      'fn yes() -> str { "OK" }',
      'fn no() -> str { "Sorry" }',
      'fn main() { print(no()) }',
      'test message(true) == "OK"',
      'test "Wrong" == yes()'
    ].join('\n')
    const failed = run('test', program, { target, coverage: true, fails: true })
    assert.equal(failed.failures.length, 1)
    assert.deepEqual(failed.coverage, {
      covered: 2, total: 3, calls: { message: 1, yes: 2, no: 0 }, uncovered: ['no']
    })
    const passed = run('test', program.replace('"Wrong"', '"OK"'), { target, coverage: true })
    assert.deepEqual(passed.coverage, failed.coverage)

    const loops = [
      'fn bound(n:i32)->i32 { n }',
      'fn add(a:i32,b:i32)->i32 { a + b }',
      'fn sum(a:i32,b:i32)->i32 !pure { let mut s = 0;',
      '    for i in bound(a)..bound(b) { s = add(s, i); } s }',
      'test sum(-2, 2) == -2',
      'test sum(5, 2) == 0',
      'test sum(0, 0) == 0',
      'fn main() {}'
    ].join('\n')
    assert.deepEqual(run('test', loops, { target, coverage: true }).coverage.calls,
      { bound: 6, add: 4, sum: 3 })

    // Both bounds are evaluated once, even for a reversed range. The last
    // iteration must finish without incrementing a maximum integer.
    const inclusive = [
      'fn bound(n:i64)->i64 { n }',
      'fn sum(a:i64,b:i64)->i64 { let mut s = 0;',
      '    for i in bound(a)..=bound(b) { s = s + i; } s }',
      'test sum(-2, 1) == -2',
      'test sum(-9223372036854775808, -9223372036854775808) == -9223372036854775808',
      'test sum(9223372036854775807, 9223372036854775807) == 9223372036854775807',
      'test sum(9223372036854775807, -9223372036854775808) == 0',
      'fn last(a:u64,b:u64)->u64 { let mut n = 0; for i in a..=b { n = i; } n }',
      'test for n in 18446744073709551614..=18446744073709551615 { last(n, n) == n }',
      'test last(18446744073709551614, 18446744073709551615) == 18446744073709551615',
      'fn main() {}'
    ].join('\n')
    assert.deepEqual(run('test', inclusive, { target, coverage: true }).coverage.calls,
      { bound: 8, sum: 4, last: 3 })

    // A break ends only the inner loop. Count each condition check, including
    // the final false check when the loop reaches the end without a break.
    const groups = [
      'fn pending(i:u32, n:u32)->bool { i < n }',
      'fn count(n:u32)->str !pure {',
      '    let mut total = 0;',
      '    for size in [0, n, 3] {',
      '        let mut i = 0;',
      '        while pending(i, size) {',
      '            i = i + 1;',
      '            if i == 1 { continue; }',
      '            if i == 3 { break; }',
      '            total = total + 1;',
      '        }',
      '    }',
      '    if total > 1 { "Many" } else { "One" }',
      '}',
      'test count(4) == "Many"',
      'test count(1) == "One"',
      'fn main() {}'
    ].join('\n')
    assert.deepEqual(run('test', groups, { target, coverage: true }).coverage.calls,
      { pending: 13, count: 2 })

    // Ranges and lists charge their full length up front, even with break.
    // The while loop charges only its two iterations, despite continue.
    const limit = [
      'fn work(n:u64)->u64 { for i in 0..n {} n }',
      'fn through(n:u64)->u64 {',
      '    for i in 2..=0 {}',
      '    for i in 0..=n { break; }',
      '    work(1)',
      '}',
      'fn outer(n:u64)->u64 { for j in 0..2 { let x = work(n); } n }',
      'fn mixed(n:u64)->u64 {',
      '    for i in 0..n { break; }',
      '    for item in ["Tea", "Milk"] { break; }',
      '    let mut ticks = 0;',
      '    while ticks < 2 { ticks = ticks + 1; continue; }',
      '    ticks',
      '}',
      'test work(1000000) == 1000000',
      'test through(999998) == 1',
      'test outer(499999) == 499999',
      'test mixed(999996) == 2',
      'fn main() {}'
    ].join('\n')
    assert.equal(run('test', limit, { target, coverage: true }).tests, 4)
    for (const test of [
      'outer(500000)', 'work(18446744073709551615)', 'mixed(999997)',
      'through(999999)', 'through(18446744073709551615)'
    ]) {
      const over = run('test', limit + '\ntest ' + test + ' == 0', { target, coverage: true, fails: true })
      assert.equal(over.code, 'runtime')
      assert.match(over.message, /loop limit exceeded/)
    }
    const overflow = 'fn count(n:u8)->u8 { let mut x=n; for i in 0..2 { x=x+1; } x } test count(254)==0 fn main(){}'
    assert.equal(run('test', overflow, { target, coverage: true, fails: true }).code, 'runtime')
  }
  // Replay always verifies both targets.
  assert.equal(run('replay', extended, { reply }).tests, 606)
  console.log('Repair checks passed, including 606 independent prices on native and WASI.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
