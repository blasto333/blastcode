// Offline end-to-end checks. Only the test harness runs, never the application's main.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'

const cli = resolve(process.argv[2])
const command = promisify(execFile)
const cwd = mkdtempSync(join(tmpdir(), 'blasto explore-'))
const main = 'function main(input: u8): void { console.log(input); }'
const rule = 'function check(n: u8): boolean { return n < 3; }\ntest(check(2) === true);\n' + main
const left = 'function check(a:u8,b:u8): u8 { return a + b; }\ntest(check(2, 0) === 2);\n' + main
const right = 'function check(kids: u8, // comment\n staff: u8): u8 { return kids; }\n' + main + ' // EOF'
const preview = ['first.blasto', '--function', 'check']
const compare = ['--against', 'second.blasto']
const targets = ['native', 'wasm32-wasip1']

async function run({ a = rule, b, extra = [], args = preview, failure, issue, text = false, shim = false } = {}) {
  const first = join(cwd, 'first.blasto'), second = join(cwd, 'second.blasto')
  writeFileSync(first, a)
  writeFileSync(second, b ?? '')
  const env = { ...process.env }
  if (shim) env.PATH = cwd + ':' + env.PATH
  const flags = ['explore', ...args, ...(b === undefined ? [] : compare), ...extra]
  if (!text) flags.push('--json')
  const out = await command(cli, flags, { cwd, env, timeout: 30000 }).catch(e => e)
  assert.equal(out.code ?? 0, failure || issue ? 1 : 0, out.stderr + out.stdout)
  assert.equal(out.stderr, '')
  assert.equal(readFileSync(first, 'utf8'), failure === 'stale' ? a + '// edited' : a)
  assert.equal(readFileSync(second, 'utf8'), b ?? '')
  if (text) return out.stdout
  const data = JSON.parse(out.stdout)
  assert.equal(data.ok, !failure && !issue, out.stdout)
  if (failure) {
    assert.equal(data.code, failure, out.stdout)
    assert.equal(data.example, undefined)
  } else if (issue) assert.equal(data.status, issue, out.stdout)
  return data
}

try {
  const found = await run({ issue: 'counterexample' })
  assert.deepEqual(found, {
    schema: 1, ok: false, status: 'counterexample', function: 'check', max: 5,
    cases: 6, tests: 1, against_tests: null, targets,
    example: { inputs: [3], call: 'check(3)', result: 'false', against_result: null, test: 'test(check(3) === true);' }
  })
  const pass = await run({ extra: ['--max', '2'] })
  assert.equal(pass.status, 'no_counterexample')
  assert.equal(pass.example, null)
  assert.equal(pass.cases, 3)
  assert.match(await run({ extra: ['--max', '0'], text: true }), /does not prove correctness/)

  const different = { a: left, b: right, issue: 'disagreement' }
  assert.deepEqual(await run(different), {
    schema: 1, ok: false, status: 'disagreement', function: 'check', max: 5,
    cases: 36, tests: 1, against_tests: 0, targets,
    example: { inputs: [0, 1], call: 'check(0, 1)', result: '1', against_result: '0', test: 'test(check(0, 1) === ?);' }
  })
  const question = await run({ ...different, text: true })
  assert.match(question, /Which answer is right\?\r?\ntest\(check\(0, 1\) === \?\);/)
  assert.match(question, /first file passed 1 existing test/)
  assert.match(question, /second file has 0 existing tests/)
  const same = await run({ a: left, b: left.replace('a + b', 'b + a'), extra: ['--max', '15'] })
  assert.equal(same.status, 'no_difference')
  assert.equal(same.cases, 256)
  assert.equal(same.example, null)

  // The smallest sum beats lexicographic order. Equal sums choose the smaller first input.
  const pair = body => 'function check(x:u8,y:u8): boolean { return ' + body + '; }\n' + main
  assert.deepEqual((await run({ a: pair('x === y'), issue: 'counterexample' })).example.inputs, [0, 1])
  assert.deepEqual((await run({ a: pair('(x === 0 ? y < 2 : false)'), b: pair('true'),
    issue: 'disagreement' })).example.inputs, [1, 0])
  const large = 'function check(n:u64): u64 { return 18446744073709551615; } ' + main
  assert.equal((await run({ a: large, b: large.replace('18446744073709551615', 'n'), issue: 'disagreement' }))
    .example.result, '18446744073709551615')
  const signed = 'function check(n:u8): i8 { return -1; } ' + main
  assert.equal((await run({ a: signed, b: signed.replace('-1', '0'), issue: 'disagreement' })).example.result, '-1')

  for (const extra of [['--max', '16'], ['--max', '-1'], ['--max', '+1'], ['--max', '1', '--max', '2'],
    ['--against', 'file.php'], ['--model', 'demo'], ['--apply'], ['--configured']]) {
    await run({ extra, failure: 'usage' })
  }
  for (const args of [['first.blasto'], ['--function', 'check']]) await run({ args, failure: 'usage' })
  for (const a of [left, rule.replace('function check', 'function other'), rule.replace('u8', 'i8'), rule.replace('n: u8', ''),
    rule.replace('n: u8', 'n:u8,b:u8,c:u8')]) {
    await run({ a, failure: 'scope' })
  }
  await run({ a: rule + ' function check(n:u8): boolean {return true;}', failure: 'parse' })
  await run({ args: ['first.blasto', '--function', 'check(0) === true'], failure: 'scope' })
  await run({ a: left, b: right.replace('staff: u8', 'staff: u32'), failure: 'signature' })
  await run({ a: left, b: right.replace('): u8', '): i8'), failure: 'signature' })
  await run({ a: left.replace('=== 2', '=== 3'), b: right, failure: 'existing_tests' })
  assert.equal((await run({ a: left, b: right + '\ntest(check(1, 1) === 2);', failure: 'existing_tests' }))
    .file, 'second.blasto')
  // A later crash invalidates an earlier counterexample.
  await run({ a: rule.replace('n < 3', '(n === 0 ? false : 1 / (5 - n) === 0)'), failure: 'runtime' })
  assert.deepEqual(readdirSync(cwd).sort(), ['first.blasto', 'second.blasto'])

  // A reviewer supplies a complete example. Neither implementation gets to choose the answer.
  const reviewed = ['--expect', 'check(0, 1) === 1']
  const save = ['--save-as', 'adult.tests']
  const draft = await run({ ...different, extra: ['--expect', 'check(0, 1) === 2'] })
  assert.equal(draft.example.test, 'test(check(0, 1) === 2);')
  assert.equal(draft.example.saved, undefined)
  const seat = await run({ extra: ['--expect', 'check(3) === false'], issue: 'counterexample' })
  assert.equal(seat.example.test, 'test(check(3) === false);')
  for (const extra of [save, [...reviewed, '--save-as', 'copy.blasto'], [...reviewed, ...reviewed]]) {
    await run({ ...different, extra, failure: 'usage' })
  }
  for (const test of ['check(0, 2) === 2', 'other(0, 1) === 1', 'check(0, 1) === true',
    'check(0, 1) === 256', 'check(0, 1) === 1 + 0', 'check(0, 1) === 1\ntest(check(0, 0) === 0);']) {
    await run({ ...different, extra: ['--expect', test, ...save], failure: 'expectation' })
  }
  await run({ a: left, b: left, extra: [...reviewed, ...save], failure: 'expectation' })
  assert.deepEqual(readdirSync(cwd).sort(), ['first.blasto', 'second.blasto'])
  const saved = await run({ ...different, extra: [...reviewed, ...save] })
  assert.equal(saved.example.saved, true)
  assert.equal(saved.example.test, 'test(check(0, 1) === 1);')
  const path = join(cwd, 'adult.tests')
  assert.equal(readFileSync(path, 'utf8'), 'test(check(0, 1) === 1);\n')
  await run({ ...different, extra: ['--expect', 'check(0, 1) === 0', ...save], failure: 'save' })
  for (const target of [[], ['--target', 'wasm32-wasip1']]) {
    for (const [file, tests, failures] of [['first.blasto', 2, 0], ['second.blasto', 1, 1]]) {
      const args = ['test', file, '--extra-tests', 'adult.tests', '--coverage', '--json', ...target]
      const out = await command(cli, args, { cwd, timeout: 30000 }).catch(e => e)
      assert.equal(out.code ?? 0, failures, out.stderr + out.stdout)
      const report = JSON.parse(out.stdout)
      assert.equal(report.ok, failures === 0)
      assert.equal(report.tests, tests)
      assert.deepEqual(report.coverage.calls, { check: tests })
      assert.equal(report.failures.length, failures)
      if (failures) {
        assert.equal(report.failures[0].file, 'adult.tests')
        assert.equal(report.failures[0].line, 1)
      }
    }
  }
  assert.equal(readFileSync(path, 'utf8'), 'test(check(0, 1) === 1);\n')
  assert.equal(readFileSync(join(cwd, 'first.blasto'), 'utf8'), left)
  assert.equal(readFileSync(join(cwd, 'second.blasto'), 'utf8'), right)

  const runExtra = async (extra, status = 1) => {
    const result = await command(cli, ['test', 'first.blasto', '--json', ...extra], { cwd }).catch(e => e)
    assert.equal(result.code ?? 0, status, result.stderr + result.stdout)
    return JSON.parse(result.stdout)
  }
  const visible = ['--extra-tests', 'review.tests']
  for (const bad of [['--doc'], ['--isolate'], visible]) {
    assert.equal((await runExtra([...visible, ...bad])).code, 'usage')
  }
  assert.equal((await runExtra(['--extra-tests', 'first.blasto'])).code, 'usage')
  const review = join(cwd, 'review.tests')
  for (const bad of ['// empty', 'a'.repeat(16385), 'test(check(1, 0) === 1); function helper(): u8 { return 1; }',
    'test(check(1, 0) === check(1, 0));', 'test(check(1 + 0, 0) === 1);', 'test(missing(1, 0) === 1);']) {
    writeFileSync(review, bad)
    const rejected = await runExtra(visible)
    assert.equal(rejected.code, 'extra_tests')
    assert.equal(rejected.file, 'review.tests')
  }
  writeFileSync(review, '// wrong type\ntest(check(0, 1) === false);')
  const illTyped = await runExtra(visible)
  assert.equal(illTyped.code, 'compile')
  assert.equal(illTyped.file, 'review.tests')
  assert.equal(illTyped.line, 2)
  writeFileSync(review, '// one file, two helpers\ntest(check(0, 1) === 1);\ntest(room.count(3) === 2);')
  const inline = left.replace('=== 2', '=== 1') + '\nfunction room.count(n: u8): u8 { return n; }\n'
  writeFileSync(join(cwd, 'first.blasto'), inline)
  const combined = await runExtra(visible)
  assert.equal(combined.tests, 3)
  assert.deepEqual(combined.failures.map(f => [f.file, f.line]), [[undefined, 2], ['review.tests', 3]])
  const message = await command(cli, ['test', 'first.blasto', ...visible], { cwd }).catch(e => e)
  assert.match(message.stdout, /review\.tests:3: room\.count\(3\) returned 3, expected 2/)
  assert.match(message.stdout, /first\.blasto:2: check\(2, 0\) returned 2, expected 1/)

  // A person can also try a wider rule before putting it in the program.
  writeFileSync(join(cwd, 'first.blasto'), left)
  writeFileSync(review, 'test.each(0, 4, n => check(0, n) === n);')
  for (const flags of [[], ['--target', 'wasm32-wasip1']]) {
    assert.equal((await runExtra([...visible, ...flags], 0)).tests, 5)
  }
  writeFileSync(join(cwd, 'first.blasto'), left + '\ntest.each(0, 253, i => check(i, 0) === i);')
  const tooMany = await runExtra(visible)
  assert.equal(tooMany.code, 'parse')
  assert.equal(tooMany.file, 'review.tests')
  assert.equal(tooMany.line, 1)

  if (process.platform !== 'win32') {
    // With --max 0, the real native value is true. Simulate a conflicting WASI result.
    writeFileSync(join(cwd, 'node'), '#!/bin/sh\nprintf "0\\tfalse\\tfalse\\ttrue\\n"\n', { mode: 0o700 })
    const one = { a: 'function check(n:u8): boolean {return true;} ' + main, extra: ['--max', '0'], shim: true }
    await run({ ...one, failure: 'target_mismatch' })
    // Simulate an external edit during the WASI run. Even matching results are stale.
    writeFileSync(join(cwd, 'node'), '#!/bin/sh\nprintf "// edited" >> "${0%/*}/first.blasto"\nprintf "0\\ttrue\\ttrue\\ttrue\\n"\n')
    await run({ ...one, failure: 'stale' })
    // A failed search must never publish a reviewed case.
    const guarded = { a: one.a.replace('true', 'false'), shim: true,
      extra: [...one.extra, '--expect', 'check(0) === false', '--save-as', 'unsafe.tests'] }
    const node = join(cwd, 'node')
    writeFileSync(node, '#!/bin/sh\nprintf "0\\ttrue\\ttrue\\ttrue\\n"\n')
    await run({ ...guarded, failure: 'target_mismatch' })
    writeFileSync(node, '#!/bin/sh\nprintf "// edited" >> "${0%/*}/first.blasto"\nprintf "0\\tfalse\\tfalse\\ttrue\\n"\n')
    await run({ ...guarded, failure: 'stale' })
    assert.ok(!readdirSync(cwd).includes('unsafe.tests'))
  }
  console.log('Bounded search, reviewed examples, unchanged files and error checks passed.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
