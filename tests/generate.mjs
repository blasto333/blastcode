// Offline generation contract. No live provider or edits in the checkout.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { closeSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const cli = resolve(process.argv[2])
const source = readFileSync(new URL('../examples/generation/quote.blasto', import.meta.url), 'utf8')
const recorded = readFileSync(new URL('../examples/generation/reply.json', import.meta.url), 'utf8')
const patch = JSON.parse(recorded)
const hash = text => createHash('sha256').update(text).digest('hex')
const cwd = mkdtempSync(join(tmpdir(), 'blasto generate-'))

function generate(text, reply, errorCode) {
  const args = ['generate', 'quote.blasto', '--function', 'quote', '--json']
  const inputs = { 'quote.blasto': text }
  if (reply !== undefined) {
    args.push('--reply', 'reply.json')
    inputs['reply.json'] = reply
  }
  for (const [name, data] of Object.entries(inputs)) writeFileSync(join(cwd, name), data)
  const output = join(cwd, 'out.json')
  const fd = openSync(output, 'w')
  try {
    const result = spawnSync(cli, args, { cwd, stdio: ['ignore', fd, 'inherit'], timeout: 60000 })
    if (result.error) throw result.error
    for (const [name, data] of Object.entries(inputs)) {
      assert.equal(readFileSync(join(cwd, name), 'utf8'), data, 'changed ' + name)
    }
    const raw = readFileSync(output, 'utf8')
    assert.equal(result.status, errorCode ? 1 : 0, raw)
    const json = JSON.parse(raw)
    if (errorCode) {
      assert.equal(json.ok, false)
      assert.equal(json.code, errorCode, raw)
    }
    return json
  } finally {
    closeSync(fd)
  }
}

try {
  const request = generate(source)
  assert.deepEqual(request, {
    schema: 1, id: 'quote.body', rev: hash(source), line: 2,
    signature: 'function quote(quantity: u32, price: u32): u32', expression: '?body',
    examples: [
      { line: 5, expr: 'quote(2, 5)', want: '10' },
      { line: 6, expr: 'quote(3, 4)', want: '12' },
      { line: 7, expr: 'quote(0, 7)', want: '0' },
    ],
  })
  assert.deepEqual(generate(source, recorded), {
    ...request, ok: true, replace: patch.replace, tests: 3,
    targets: ['native', 'wasm32-wasip1'], applied: false,
  })

  generate(source + '// changed\n', recorded, 'stale')
  generate(source, recorded.replace('{', '{"id":"other.body",'), 'reply')
  for (const [code, edits] of [
    ['scope', { id: 'main.body' }],
    ['reply', { tests: [] }],
    ['expression', { replace: 'quote(quantity, price)' }],
    ['expression', { replace: 'const x = 0; ' + patch.replace }],
    ['expression', { replace: 'for (let i = 0; i < quantity; i++) {} ' + patch.replace }],
    ['expression', { replace: patch.replace + '; } test(1 === 1); function extra(): u64 { return 0' }],
    ['compile', { replace: 'u64(quantity)' }],
    ['regression', { replace: '10' }],
    ['runtime', { replace: 'price / quantity' }],
  ]) {
    generate(source, JSON.stringify({ ...patch, ...edits }), code)
  }

  const route = source.replace('function quote', '@GET("/quote") function quote')
  assert.deepEqual(generate(route), { ...request, rev: hash(route) })

  const withoutTests = source.replace(/^test\(.*$/gm, '')
  for (const [code, text] of [
    ['hole', source.replace('?body', '0')],
    ['hole', source.replace('return ?body;', 'return 0; // ?body')],
    ['hole', source.replace('?body', '"?body"')],
    ['hole', source.replace('return ?body;', 'const x = ?body; return x;')],
    ['hole', source.replace('?body', '?body + 1')],
    ['hole', source + '// ?body\n'],
    ['scope', 'function quote(): void { console.log(?body); } function main(): void { quote(); }'],
    ['parse', source + 'function quote(): u64 { return 2; }'],
    ['no_tests', withoutTests],
    ['no_tests', withoutTests + 'test(1 === 1);'],
    ['oracle', source.replace('=== 10', '=== quote(2, 5)')],
    ['compile', source.replace('=== 10', '=== "10"')],
  ]) {
    generate(text, undefined, code)
  }

  // Requesting context must skip execution and keep unrelated code private.
  // Verifying the proposal must still run every original test.
  const extra = source.replace('price:', '// private\n price:') +
    'function hidden(n: u8): u8 { return n + 1; } test(hidden(255) === 0);'
  const context = generate(extra)
  assert.deepEqual(context, { ...request, rev: hash(extra), line: 3,
    examples: request.examples.map(e => ({ ...e, line: e.line + 1 })) })
  generate(extra, JSON.stringify({ ...patch, rev: context.rev }), 'runtime')
  const wide = source.replace('): u32', '): u64') + 'test(quote(4294967295, 2) === 8589934590);'
  const proposal = replace => JSON.stringify({ ...patch, rev: hash(wide), replace })
  generate(wide, proposal('u64(quantity * price)'), 'runtime')
  assert.equal(generate(wide, proposal('u64(quantity) * u64(price)')).tests, 4)
  console.log('Generation checks passed on native and WASI. Source and reply unchanged.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
