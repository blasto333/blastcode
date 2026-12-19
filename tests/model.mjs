// Exercise the embedded adapter with synthetic fetch responses. No listener,
// model, credentials, packages or network access are needed.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { Readable } from 'node:stream'
import { Script } from 'node:vm'

const adapter = new Script(readFileSync(new URL('../src/model.cjs', import.meta.url), 'utf8'))
const repair = {
  schema: 1, id: 'due.body', rev: 'a'.repeat(64), line: 4,
  signature: 'fn due(cents: u32, pct: u8) -> u32 !pure',
  expression: 'cents - checked_u32((u64(cents) * u64(pct)) / 100)',
  failure: { line: 7, expr: 'due(101, 50)', got: '51', want: '50' }
}
const generate = {
  schema: 1, id: 'quote.body', rev: 'b'.repeat(64), line: 2,
  signature: 'fn quote(cents: u32, units: u32) -> u64 !pure',
  expression: '?body', examples: [{ line: 5, expr: 'quote(25, 4)', want: '100' }]
}
const model = 'qwen2.5-coder:7b'
const fix = 'checked_u32((u64(cents) * (100 - u64(pct))) / 100)'
const fill = 'u64(cents) * u64(units)'
const message = replace => ({ role: 'assistant', content: JSON.stringify({ replace }) })
const ollama = { message: message(fix), done: true }
const openai = { choices: [{ message: message(fill), finish_reason: 'stop' }] }

async function run({ args = ['ollama', model], input = repair, response = ollama, fails = false }) {
  const calls = []
  let deadline
  let stdout = ''
  let stderr = ''
  const raw = typeof input === 'string' ? input : JSON.stringify(input)
  const process = {
    argv: ['node', ...args], exitCode: 0, stdin: Readable.from([Buffer.from(raw)]),
    stdout: { write: s => { stdout += s } }, stderr: { write: s => { stderr += s } }
  }
  await adapter.runInNewContext({
    process, Buffer, TextDecoder,
    AbortSignal: { timeout(ms) { deadline = ms; return AbortSignal.timeout(ms) } },
    async fetch(url, options) {
      calls.push({ url, options, body: JSON.parse(options.body) })
      if (response instanceof Error) throw response
      return response instanceof Response ? response : Response.json(response)
    }
  })
  if (fails) {
    assert.equal(process.exitCode, 1)
    assert.equal(stdout, '')
    assert.match(stderr, /^[^\n]{1,90}\n$/)
    assert.doesNotMatch(stderr, /PRIVATE|Traceback|Error:/)
    assert.equal(calls.length, fails === 'before' ? 0 : 1)
    return
  }
  assert.equal(stderr, '')
  assert.equal(process.exitCode, 0)
  assert.equal(calls.length, 1)
  const [{ url, options, body }] = calls
  assert.equal(options.method, 'POST')
  assert.equal(options.redirect, 'error')
  assert.equal(options.credentials, 'omit')
  assert.ok(options.signal instanceof AbortSignal)
  assert.equal(deadline, 60000)
  assert.equal(new Headers(options.headers).has('authorization'), false)
  assert.equal(body.model, args[1])
  assert.equal(body.stream, false)
  assert.deepEqual(body.messages.map(m => m.role), ['system', 'user'])
  const { schema, id, rev, line, ...context } = input
  assert.deepEqual(JSON.parse(body.messages[1].content), context)
  assert.deepEqual(JSON.parse(stdout), { id, rev, replace: input === repair ? fix : fill })
  return { url, body }
}

const first = await run({})
assert.equal(first.url, 'http://127.0.0.1:11434/api/chat')
assert.equal(first.body.format, 'json')
assert.deepEqual(first.body.options, { temperature: 0, num_predict: 512 })
const second = await run({ args: ['openai', 'local/coder'], input: generate, response: openai })
assert.equal(second.url, 'http://127.0.0.1:1234/v1/chat/completions')
assert.deepEqual(second.body.response_format, { type: 'json_object' })
assert.equal(second.body.temperature, 0)
assert.equal(second.body.max_tokens, 512)
assert.equal((await run({ args: ['ollama', model, '3456'] })).url, 'http://127.0.0.1:3456/api/chat')

for (const args of [
  ['unknown', model], ['openai'], ['ollama', 'coder:cloud'], ['ollama', 'coder-CLOUD:1'],
  ['openai', 'http://external'], ['ollama', 'secret@host'], ['openai', model, '1234', 'extra'],
  ...['0', '65536', '1234@external', '12.3', '1234/other'].map(port => ['ollama', model, port])
]) await run({ args, fails: 'before' })

for (const input of [
  '{', JSON.stringify(repair).replace('{', '{"id":"other.body",'), JSON.stringify(repair) + '{}',
  { ...repair, schema: true }, { ...repair, id: 'other.body' }, { ...repair, rev: 'a' },
  { ...repair, line: 0 }, { ...repair, signature: 'fn due() -> u32' }, { ...repair, failure: {} },
  { ...repair, expression: 'π'.repeat(33000) }, { ...repair, expression: '"'.repeat(20000) },
  { ...repair, examples: [] }, { ...generate, examples: [] }, { ...generate, examples: [{}] }
]) await run({ input, fails: 'before' })

for (const response of [
  new Error('PRIVATE'), new Response('PRIVATE', { status: 500 }),
  Response.redirect('https://example.invalid/'), new Response('PRIVATE'),
  { ...ollama, ignored: 'π'.repeat(33000) }, { ...ollama, done: false },
  { ...ollama, done_reason: 'length' }, { message: message('π'.repeat(8200)) },
  { message: { ...message(fix), tool_calls: [{}] } },
  ...['PRIVATE', '{"replace":"x","replace":"y"}', '{"replace":"x","rev":"abc"}',
    '{"replace":42}', '{"replace":"  "}'].map(content => ({ message: { content } }))
]) await run({ response, fails: 'after' })

for (const choices of [[], [...openai.choices, ...openai.choices],
  [{ message: message(fill), finish_reason: 'length' }],
  [{ message: { ...message(fill), refusal: 'PRIVATE' } }]]) {
  await run({ args: ['openai', model], response: { choices }, fails: 'after' })
}
console.log('Local Ollama and OpenAI-compatible adapter checks passed with mocked fetch.')
