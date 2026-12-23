// Exercise the embedded adapter with synthetic fetch responses. No listener,
// model, credentials, packages or network access are needed.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { Readable } from 'node:stream'
import { Script } from 'node:vm'

const adapter = new Script(readFileSync(new URL('../src/model.cjs', import.meta.url), 'utf8'))
const repair = {
  schema: 1, id: 'due.body', rev: 'a'.repeat(64), line: 4,
  signature: 'function due(cents: u32, pct: u8): u32',
  expression: 'cents - checked_u32((u64(cents) * u64(pct)) / 100)',
  failure: { line: 7, expr: 'due(101, 50)', got: '51', want: '50' }
}
const generate = {
  schema: 1, id: 'quote.body', rev: 'b'.repeat(64), line: 2,
  signature: 'function quote(cents: u32, units: u32): u64',
  expression: '?body', examples: [{ line: 5, expr: 'quote(25, 4)', want: '100' }]
}
const model = 'qwen2.5-coder:7b'
const suggest = { schema: 1, id: 'due.inputs', rev: repair.rev, signature: repair.signature }
const inputs = ['10, 0', '19, 50']
const fix = 'checked_u32((u64(cents) * (100 - u64(pct))) / 100)'
const fill = 'u64(cents) * u64(units)'
const message = replace => ({ role: 'assistant', content: JSON.stringify({ replace }) })
const ollama = { message: message(fix), done: true }
const openai = { choices: [{ message: message(fill), finish_reason: 'stop' }] }
const fakeKey = 'PRIVATE-TEST-ONLY-credential'

async function run({ args = ['ollama', model], input = repair, response = ollama, fails = false, key }) {
  const calls = []
  let deadline
  let stdout = ''
  let stderr = ''
  const raw = typeof input === 'string' ? input : JSON.stringify(input)
  const process = {
    argv: ['node', ...args], exitCode: 0, stdin: Readable.from([Buffer.from(raw)]),
    env: key === undefined ? {} : { BLASTO_REMOTE_KEY: key },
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
  for (const call of calls) {
    assert.doesNotMatch(call.url + call.options.body, /PRIVATE|hidden_tests|\.blasto|\.bak/)
    assert.equal(call.options.redirect, 'error')
    assert.equal(call.options.credentials, 'omit')
  }
  assert.doesNotMatch(stdout + stderr, /PRIVATE/)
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
  const { schema, id, rev, line, ...context } = input
  const headers = Object.fromEntries(new Headers(options.headers))
  const common = { 'content-type': 'application/json', 'accept-encoding': 'identity' }
  if (!args[0].startsWith('remote-')) {
    assert.deepEqual(headers, common)
    assert.equal(body.model, args[1])
    assert.equal(body.stream, false)
    assert.deepEqual(body.messages.map(m => m.role), ['system', 'user'])
    assert.deepEqual(JSON.parse(body.messages[1].content), context)
  } else {
    assert.doesNotMatch(options.body, /"rev"|\.body/)
    assert.ok(!options.body.includes(rev))
    assert.ok(!options.body.includes(id))
  }
  assert.deepEqual(JSON.parse(stdout), input === suggest ? { id, rev, inputs } :
    { id, rev, replace: input.failure ? fix : fill })
  return { url, body, headers }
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
  '{', '{"id":"other.body",' + JSON.stringify(repair).slice(1), JSON.stringify(repair) + '{}',
  { ...repair, schema: true }, { ...repair, id: 'other.body' }, { ...repair, rev: 'a' },
  { ...repair, line: 0 }, { ...repair, signature: 'function due(): void' }, { ...repair, failure: {} },
  { ...repair, signature: 'function due(n: str): u32' }, { ...repair, signature: 'function due(untyped): u32' },
  { ...repair, expression: 'π'.repeat(33000) }, { ...repair, expression: '"'.repeat(20000) },
  { ...suggest, examples: [] }, { ...suggest, id: 'other.inputs' },
  { ...suggest, signature: 'function due(// PRIVATE\ncents: u32): u32' },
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

// A credential in the process environment must never authorize a local endpoint.
await run({ key: fakeKey })
const workedExample = '\nGive only the new right-hand side'
const localPrompt = first.body.messages[0].content
assert.ok(localPrompt.includes(workedExample))
assert.match(localPrompt, /"replace":"seats - used"/)
assert.equal(second.body.messages[0].content, localPrompt)
const prompt = localPrompt.slice(0, localPrompt.indexOf(workedExample))
const providers = [
  {
    args: ['remote-openai', 'gpt-5.2'],
    url: 'https://api.openai.com/v1/responses',
    auth: { authorization: 'Bearer ' + fakeKey },
    payload: (model, input) => ({
      model, instructions: prompt, input, store: false, max_output_tokens: 2048,
      text: { format: { type: 'json_schema', name: 'blasto_reply', strict: true,
        schema: { type: 'object', properties: { replace: { type: 'string' } },
          required: ['replace'], additionalProperties: false } } }
    }),
    answer: text => ({ status: 'completed', error: null, incomplete_details: null,
      output: [{ type: 'reasoning', summary: [] }, { type: 'message', status: 'completed',
        role: 'assistant', content: [{ type: 'output_text', text, annotations: [] }] }] }),
    invalid: ({ output }) => [
      { status: 'incomplete' }, { incomplete_details: { reason: 'max_output_tokens' } },
      { output: [...output, output[1]] }, { output: [output[0]] },
      { output: [{ type: 'reasoning', status: 'incomplete' }, output[1]] },
      { output: [...output, { type: 'function_call', name: 'PRIVATE' }] },
      { output: [{ ...output[1], status: 'incomplete' }] },
      { output: [{ ...output[1], content: [{ type: 'refusal', refusal: 'PRIVATE' }] }] },
      { output: [{ ...output[1], content: [...output[1].content, ...output[1].content] }] }
    ]
  },
  {
    args: ['remote-anthropic', 'claude-sonnet-4-6'],
    url: 'https://api.anthropic.com/v1/messages',
    auth: { 'x-api-key': fakeKey, 'anthropic-version': '2023-06-01' },
    payload: (model, content) => ({
      model, system: prompt, messages: [{ role: 'user', content }], max_tokens: 2048
    }),
    answer: text => ({ type: 'message', role: 'assistant', stop_reason: 'end_turn', content: [
      { type: 'thinking', thinking: 'PRIVATE' }, { type: 'redacted_thinking', data: 'PRIVATE' },
      { type: 'text', text }
    ] }),
    invalid: ({ content }) => [
      { stop_reason: 'max_tokens' }, { stop_reason: 'refusal' }, { role: 'user' },
      { content: [...content, { type: 'tool_use' }] }, { content: content.slice(0, 2) },
      { content: [...content, { type: 'thinking' }] },
      { content: [...content, content[2]] }
    ]
  },
  {
    args: ['remote-gemini', 'gemini-2.5-pro'],
    url: 'https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent',
    auth: { 'x-goog-api-key': fakeKey },
    payload: (_, text) => ({
      systemInstruction: { parts: [{ text: prompt }] },
      contents: [{ role: 'user', parts: [{ text }] }],
      generationConfig: { responseMimeType: 'application/json', maxOutputTokens: 2048 }
    }),
    answer: text => ({ candidates: [{ finishReason: 'STOP', content: { role: 'model',
      parts: [{ text: 'PRIVATE', thought: true }, { text, thoughtSignature: 'PRIVATE' }] } }] }),
    invalid: ({ candidates: [c] }) => [
      { promptFeedback: { blockReason: 'SAFETY' } }, { candidates: [c, c] },
      { candidates: [{ ...c, finishReason: 'MAX_TOKENS' }] },
      { candidates: [{ ...c, finishReason: 'SAFETY' }] },
      ...[[{ functionCall: {} }], [{ text: 'PRIVATE', thought: true, functionCall: {} }],
        [c.content.parts[1]]].map(extra => ({ candidates: [{ ...c, content: {
          ...c.content, parts: [...c.content.parts, ...extra]
        } }] }))
    ]
  }
]

for (const provider of providers) {
  const { args, answer, auth, invalid, payload } = provider
  const config = { args, key: fakeKey }
  const testRequest = await run({ ...config, input: suggest, response: answer(JSON.stringify({ inputs })) })
  const body = testRequest.body
  const sent = body.input ?? body.messages?.[0].content ?? body.contents[0].parts[0].text
  assert.deepEqual(JSON.parse(sent), { signature: suggest.signature })
  assert.match(body.instructions ?? body.system ?? body.systemInstruction.parts[0].text, /"inputs"/)
  if (args[0] === 'remote-openai') {
    assert.deepEqual(body.text.format.schema, { type: 'object', additionalProperties: false,
      properties: { inputs: { type: 'array', items: { type: 'string' } } }, required: ['inputs'] })
  }
  for (const reply of [{ replace: '7' }, { inputs, want: '7' }, { inputs: [] }, { inputs: [1] }]) {
    await run({ ...config, input: suggest, response: answer(JSON.stringify(reply)), fails: 'after' })
  }
  for (const input of [repair, generate]) {
    const { schema, id, rev, line, ...context } = input
    const response = answer(message(input === repair ? fix : fill).content)
    const sent = await run({ ...config, input, response })
    assert.equal(sent.url, provider.url)
    assert.deepEqual(sent.headers, { ...first.headers, ...auth })
    assert.deepEqual(sent.body, payload(args[1], JSON.stringify(context)))
  }
  for (const key of [undefined, '', ' space', 'PRIVATE\nheader', 'π', 'a'.repeat(1025)]) {
    await run({ args, key, fails: 'before' })
  }
  for (const name of ['x/y', '../outside', 'x..y', '.dot', 'x?key=bad', 'x:1234', 'x%2fy', 'a'.repeat(129)]) {
    await run({ ...config, args: [args[0], name], fails: 'before' })
  }
  await run({ ...config, args: [...args, '1234'], fails: 'before' })
  for (const input of [{ ...repair, path: 'PRIVATE' }, { ...generate, hidden_tests: [] },
    { ...repair, expression: fakeKey }, { ...generate, expression: 'π'.repeat(33000) },
    { ...repair, expression: '"'.repeat(20000) }]) {
    await run({ ...config, input, fails: 'before' })
  }

  const valid = answer(message(fix).content)
  const commented = {
    ...repair, signature: 'function due(// PRIVATE\ncents: u32, pct: u8): u32',
    expression: 'cents - // PRIVATE\nu32(pct)',
    failure: { ...repair.failure, expr: 'due(101, // PRIVATE\n50)' }
  }
  await run({ ...config, input: commented, response: valid })
  const urlLiteral = { ...repair, expression: '"https://example.invalid/"' }
  const literalRequest = await run({ ...config, input: urlLiteral, response: valid })
  const { schema, id, rev, line, ...literalContext } = urlLiteral
  assert.deepEqual(literalRequest.body, payload(args[1], JSON.stringify(literalContext)))
  for (const response of [
    ...invalid(valid).map(change => ({ ...valid, ...change })),
    new Error('PRIVATE'), Response.redirect('https://example.invalid/'),
    new Response('PRIVATE', { status: 429 }), new Response('PRIVATE', { status: 401 }),
    // Force duplicate top-level keys while preserving the nested payload.
    new Response('{"error":"PRIVATE","error":null,' + JSON.stringify(valid).slice(1)),
    new Response('{'), new Response(new Uint8Array([255])),
    { ...valid, error: { message: 'PRIVATE' } }, { ...valid, notes: 'π'.repeat(33000) },
    ...['PRIVATE', '{"replace":"a","replace":"b"}', '{"replace":"a","id":"x"}',
      '{"replace":42}', message('π'.repeat(8200)).content, message(fakeKey).content].map(answer)
  ]) await run({ ...config, response, fails: 'after' })
}

// Spec descriptions share the providers but return plain text.
const specs = { prompt: 'Describe the app.', content: '{"title":"Clase"}'.repeat(8000) }
const prose = 'Una clase con "cinco" plazas: reserve la suya.\nNo es JSON.'
async function describe({ args, response, key, input = specs }) {
  let sent, stdout = '', stderr = '', deadline
  const process = {
    argv: ['node', '--describe', ...args], exitCode: 0,
    stdin: Readable.from([Buffer.from(JSON.stringify(input))]),
    env: key ? { BLASTO_REMOTE_KEY: key } : {},
    stdout: { write: s => { stdout += s } }, stderr: { write: s => { stderr += s } }
  }
  await adapter.runInNewContext({
    process, Buffer, TextDecoder,
    AbortSignal: { timeout(ms) { deadline = ms; return AbortSignal.timeout(ms) } },
    async fetch(url, options) { sent = JSON.parse(options.body); return Response.json(response) }
  })
  if (sent) assert.equal(deadline, 300000)
  return { sent, stdout, stderr, code: process.exitCode }
}
const said = content => ({ role: 'assistant', content })
for (const [args, response] of [
  [['ollama', model], { message: said(prose), done: true, done_reason: 'stop' }],
  [['openai', model], { choices: [{ message: said(prose), finish_reason: 'stop' }] }],
  ...providers.map(({ args, answer }) => [args, answer(prose)])
]) {
  const key = args[0].startsWith('remote-') ? fakeKey : undefined
  const { sent, stdout, stderr, code } = await describe({ args, response, key })
  assert.equal(code, 0, stderr)
  assert.equal(stdout, prose)
  const { contents, input, messages } = sent
  assert.equal(input ?? contents?.[0].parts[0].text ?? messages.at(-1).content, specs.content)
  assert.ok(JSON.stringify(sent).includes(specs.prompt))
  // Never ask for JSON, and leave room for a full description.
  assert.doesNotMatch(JSON.stringify(sent), /json_schema|json_object|application\/json|"format"/)
  assert.ok((sent.max_output_tokens ?? sent.max_tokens ?? sent.generationConfig?.maxOutputTokens ??
    sent.options.num_predict) >= 4096)
  if (args[0] === 'ollama') assert.ok(sent.options.num_ctx > specs.content.length / 2)
  const invalid = await describe({ args, response, key, input: { prompt: '', content: 'x' } })
  assert.equal(invalid.sent, undefined)
  assert.deepEqual([invalid.code, invalid.stdout], [1, ''])
  const failed = await describe({ args, response: { error: 'PRIVATE' }, key })
  assert.deepEqual([failed.code, failed.stdout], [1, ''])
  assert.doesNotMatch(failed.stderr, /PRIVATE/)
}
console.log('Local and hosted adapter checks passed with mocked fetch only.')
