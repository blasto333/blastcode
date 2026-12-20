// No live models. The only HTTP listener is a loopback fixture.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { createHash } from 'node:crypto'
import { once } from 'node:events'
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto suggestions-'))
const file = join(cwd, 'example.blasto')
const saved = join(cwd, 'reply.json')
const source = [
  '/// PRIVATE',
  'function seats(guests: u8, // PRIVATE',
  '         staff: u8): u8 { return guests + staff; }',
  'test(seats(0, // PRIVATE',
  '           2) === 2);',
  'function unused(n: u8): u8 { return 10 / n; }',
  'test(unused(0) === 5);', // Executing the tests or main would panic.
  'function main(): void { console.log(unused(0)); }',
].join('\n')
const id = 'seats.inputs'
const rev = createHash('sha256').update(source).digest('hex')
const signature = 'function seats(guests: u8, staff: u8): u8'
const inputs = ['0, 2', '3, 1', '03,01', '1, 0']
const expected = { schema: 1, ok: true, id, rev, applied: false, model_called: false,
  suggestions: ['test(seats(3, 1) === ?);', 'test(seats(1, 0) === ?);'] }
const offline = ['--reply', 'reply.json']
const reply = (values = inputs) => JSON.stringify({ id, rev, inputs: values })
const command = promisify(execFile)
const env = { ...process.env }
for (const key of ['OPENAI_API_KEY', 'GEMINI_API_KEY', 'ANTHROPIC_API_KEY', 'BLASTO_REMOTE_KEY']) delete env[key]

async function run(args = [], { error, raw = reply(), code = source, plain = false, changed = false } = {}) {
  writeFileSync(file, code)
  writeFileSync(saved, raw)
  const flags = ['suggest-tests', 'example.blasto', '--function', 'seats', ...args]
  if (!plain) flags.push('--json')
  const result = await command(cli, flags, { cwd, env, timeout: 20000 }).catch(e => e)
  assert.equal(result.code ?? 0, error ? 1 : 0, result.stdout + result.stderr)
  assert.equal(result.stderr, '')
  assert.doesNotMatch(result.stdout, /PRIVATE/)
  assert.equal(readFileSync(saved, 'utf8'), raw)
  assert.equal(readFileSync(file, 'utf8'), changed ? code + '\n' : code)
  assert.deepEqual(readdirSync(cwd).sort(), ['example.blasto', 'reply.json'])
  if (plain) return result.stdout
  const data = JSON.parse(result.stdout)
  if (error) {
    assert.equal(data.ok, false)
    assert.equal(data.code, error, result.stdout)
    assert.ok(!data.suggestions)
  }
  return data
}

let calls = 0
let answer = { inputs }
let editDuringRequest = false
const server = createServer(async (req, res) => {
  calls++
  assert.equal(req.method, 'POST')
  assert.equal(req.headers.authorization, undefined)
  let raw = ''
  for await (const chunk of req) raw += chunk
  const { messages } = JSON.parse(raw)
  assert.match(messages[0].content, /"inputs"/)
  assert.deepEqual(JSON.parse(messages[1].content), { signature })
  assert.doesNotMatch(raw, /PRIVATE|guests \+ staff|unused|\.blasto|seats\.inputs/)
  assert.ok(!raw.includes(rev))
  if (editDuringRequest) writeFileSync(file, source + '\n')
  const message = { role: 'assistant', content: JSON.stringify(answer) }
  res.end(JSON.stringify(req.url === '/api/chat' ? { done: true, message } :
    { choices: [{ message, finish_reason: 'stop' }] }))
})

try {
  assert.deepEqual(await run(), { schema: 1, id, rev, signature })
  assert.deepEqual(await run(offline), expected)
  assert.match(await run(offline, { plain: true }), /test\(seats\(3, 1\) === \?\);/)
  // Deliberately repeat the top-level revision key in an otherwise valid reply.
  const duplicateRevision = '{"rev":"x",' + reply().slice(1)
  for (const raw of ['{', duplicateRevision, reply([]), reply([0]), reply(['0,\n2']),
    reply([...inputs, '5, 2']), reply(['x'.repeat(16384)]), JSON.stringify({ id, rev, inputs, want: '4' }),
    JSON.stringify({ id, rev, replace: '3, 1' })]) await run(offline, { raw, error: 'reply' })
  await run(offline, { raw: reply().replace(id, 'seats.body'), error: 'scope' })
  await run(offline, { code: source + '\n', error: 'stale' })
  await run(offline, { raw: reply(['00, 2']), error: 'no_new_inputs' })
  for (const invalid of ['3', '3, 1, 0', '256, 0', '-1, 0', 'true, 2', '3, "1"', '3, 1 + 1',
    '3, (1)', '3, unused(1)', '3, 1 // PRIVATE', '3, 1) === 4); test(seats(1, 2', '3, 1\u202e']) {
    await run(offline, { raw: reply(['1, 0', invalid]), error: 'inputs' })
  }
  const mixed = 'function seats(n: i64, s: string, b: boolean): string { return s; } function main(): void {}'
  const context = await run([], { code: mixed })
  const args = '-9223372036854775808, "a, // b", true'
  const raw = JSON.stringify({ id, rev: context.rev, inputs: [args] })
  assert.deepEqual((await run(offline, { code: mixed, raw })).suggestions, ['test(seats(' + args + ') === ?);'])
  const text = mixed.replace('return s;', 'return s.trim();')
  const textReply = JSON.stringify({ id, rev: (await run([], {code: text})).rev, inputs: [args] })
  assert.deepEqual((await run(offline, {code: text, raw: textReply})).suggestions, ['test(seats(' + args + ') === ?);'])
  for (const extra of [['--apply'], ['--isolate'], ['--hidden-tests', 'example.blasto'],
    [...offline, '--model', 'test'], ['--remote', 'openai'], ['--port', '1234']]) {
    await run(extra, { error: 'usage' })
  }
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  const local = ['--model', 'demo', '--port', String(server.address().port)]
  for (const code of [source.replace('function seats', 'function other'), 'function seats(): u8 {return 1;} function main(): void{}']) {
    await run(local, { code, error: 'scope' })
  }
  await run(local, { code: source + '\nfunction seats(n:u8): u8 { return n; }', error: 'parse' })
  await run(local, { code: source.replace('guests + staff', 'false'), error: 'compile' })
  assert.equal(calls, 0)
  for (const provider of ['ollama', 'openai']) {
    assert.deepEqual(await run([...local, '--provider', provider]), { ...expected, model_called: true })
  }
  answer = { inputs, expected: 5 }
  await run(local, { error: 'model' })
  answer = { inputs: ['2, 3) === 5'] }
  await run(local, { error: 'inputs' })
  answer = { inputs }
  editDuringRequest = true
  await run(local, { error: 'stale', changed: true })
  assert.equal(calls, 5)
  console.log('Suggestions checked with saved replies and two local mock providers. No files edited.')
} finally {
  server.close()
  rmSync(cwd, { recursive: true, force: true })
}
