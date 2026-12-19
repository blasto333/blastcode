// Offline integration test for the recorded reply. Run after installing wasm32-wasip1.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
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

function run(command, text, { reply, target, fails = false, coverage = false } = {}) {
  const args = [command, 'price.blasto', '--json']
  if (command === 'replay') args.push('--function', 'due')
  if (target) args.push('--target', target)
  if (coverage) args.push('--coverage', '--release')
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

  // A changed comment also invalidates a previously valid proposal.
  const stale = run('replay', source + '// edited\n', { reply: recorded, fails: true })
  assert.equal(stale.code, 'stale')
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
  for (const target of [undefined, 'wasm32-wasip1']) {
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
  }
  // Replay always verifies both targets.
  assert.equal(run('replay', extended, { reply }).tests, 606)
  console.log('Repair checks passed, including 606 independent prices on native and WASI.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
