// Offline only. All filesystem and provider operations use synthetic data.
import assert from 'node:assert/strict'
import test from 'node:test'
import { run } from './teacher.mjs'

const key = 'PRIVATE-fixture-key'
const lessons = Array.from({ length: 32 }, (_, i) => ({
  id: 'train_' + i, task: 'Add ' + i + ' to n.', header: `fn train_${i}(n: u32) -> u32 !pure {`,
  cases: [['PRIVATE-input', 'PRIVATE-answer']], notes: 'PRIVATE-notes'
}))
const programs = lessons.map(({ id, header }, i) => ({ id, source: header + '\n    n + ' + i + '\n}' }))
const raw = JSON.stringify({ programs: [programs[0]] })
const openai = text => ({ status: 'completed', output: [
  { type: 'reasoning', summary: ['PRIVATE'] },
  { type: 'message', role: 'assistant', status: 'completed', content: [{ type: 'output_text', text }] }
] })
const anthropic = text => ({ type: 'message', role: 'assistant', stop_reason: 'end_turn', content: [
  { type: 'thinking', thinking: 'PRIVATE' }, { type: 'text', text }
] })
const gemini = text => ({ candidates: [{ finishReason: 'STOP', content: {
  role: 'model', parts: [{ text: 'PRIVATE', thought: true }, { text, thoughtSignature: 'PRIVATE' }]
} }] })

async function exercise({ config, rows = lessons, files = [], response = openai(raw), failure, expected, exhausted }) {
  const env = {
    PROVIDER: 'openai', MODEL: 'teacher-1.2', TEACHER_KEY: key, COUNT: '1',
    GITHUB_OUTPUT: 'mock-output', UNUSED: 'PRIVATE-value', ...config
  }
  const calls = [], writes = []
  const attempt = run(env, {
    async read(url) {
      assert.equal(url.href, new URL('./lessons.json', import.meta.url).href)
      return JSON.stringify(rows)
    },
    async list(url) {
      assert.equal(url.href, new URL('./generated/', import.meta.url).href)
      if (files instanceof Error) throw files
      return files
    },
    async send(url, options) {
      calls.push({ url, options })
      if (response instanceof Error) throw response
      return response instanceof Response ? response : Response.json(response)
    },
    async append(path, line) {
      writes.push({ path, line })
      if (failure === 'write') throw Error('PRIVATE ' + line)
    }
  })
  if (failure) {
    await assert.rejects(attempt, error => {
      assert.doesNotMatch(error.message, /PRIVATE|batch=|source|train_0|\n/)
      assert.ok(error.message.length < 100)
      return true
    })
  } else await attempt
  if (exhausted) {
    assert.deepEqual(calls, [])
    assert.deepEqual(writes, [])
    return
  }
  assert.equal(calls.length, failure === 'before' ? 0 : 1)
  if (failure && failure !== 'write') assert.deepEqual(writes, [])
  if (failure === 'before') return
  const [{ url, options }] = calls
  assert.doesNotMatch(url + options.body, /PRIVATE|cases|notes/)
  assert.equal(options.method, 'POST')
  assert.equal(options.redirect, 'error')
  assert.equal(options.credentials, 'omit')
  assert.ok(options.signal instanceof AbortSignal)
  if (failure) return
  const encoded = Buffer.from(JSON.stringify({ programs: expected })).toString('base64')
  assert.deepEqual(writes, [{ path: env.GITHUB_OUTPUT, line: 'batch=' + encoded + '\n' }])
  return { url, headers: new Headers(options.headers), body: JSON.parse(options.body) }
}

for (const [provider, reply, count, endpoint, auth, credential] of [
  ['openai', openai, 1, 'https://api.openai.com/v1/responses', 'authorization', 'Bearer ' + key],
  ['anthropic', anthropic, 4, 'https://api.anthropic.com/v1/messages', 'x-api-key', key],
  ['gemini', gemini, 8, 'https://generativelanguage.googleapis.com/v1beta/models/teacher-1.2:generateContent',
    'x-goog-api-key', key]
]) test(provider + ' sends only selected lesson fields once and exports only the batch', async () => {
  const expected = programs.slice(1, count + 1)
  const { url, headers, body } = await exercise({
    config: { PROVIDER: provider, COUNT: String(count) }, files: ['train_0.json'],
    response: reply(JSON.stringify({ programs: expected })), expected
  })
  assert.equal(url, endpoint)
  assert.equal(headers.get(auth), credential)
  assert.equal(headers.get('content-type'), 'application/json')
  if (provider !== 'gemini') assert.equal(body.model, 'teacher-1.2')
  if (provider === 'openai') assert.equal(body.store, false)
  if (provider === 'anthropic') assert.equal(headers.get('anthropic-version'), '2023-06-01')
  assert.equal(body.max_output_tokens ?? body.max_tokens ?? body.generationConfig.maxOutputTokens, 4096)
  const schema = body.text?.format.schema ?? body.output_config?.format.schema ?? body.generationConfig.responseJsonSchema
  assert.equal(schema.additionalProperties, false)
  assert.deepEqual(schema.required, ['programs'])
  assert.equal(schema.properties.programs.items.additionalProperties, false)
  assert.deepEqual(schema.properties.programs.items.required, ['id', 'source'])
  const input = body.input ?? body.messages?.[0].content ?? body.contents[0].parts[0].text
  assert.deepEqual(JSON.parse(input), lessons.slice(1, count + 1).map(({ id, task, header }) => ({ id, task, header })))
})

test('missing directory, partially filled and exhausted lesson sets', async () => {
  await exercise({ files: Object.assign(Error(), { code: 'ENOENT' }), expected: [programs[0]] })
  await exercise({ config: { COUNT: '8' }, rows: lessons.slice(0, 2), files: ['train_1.json'], expected: [programs[0]] })
  await exercise({ files: lessons.map(item => item.id + '.json'), exhausted: true })
  await exercise({ files: Error('PRIVATE'), failure: 'before' })
})

test('invalid configuration, malformed lessons or oversized prompt fail before contact', async () => {
  for (const config of [
    { PROVIDER: 'local' }, { MODEL: '' }, { MODEL: '../x' }, { MODEL: 'a?key=b' }, { MODEL: 'x'.repeat(129) },
    { COUNT: '2' }, { COUNT: '08' }, { COUNT: '9' }, { TEACHER_KEY: '' }, { TEACHER_KEY: 'bad\nkey' },
    { GITHUB_OUTPUT: '' }, { MODEL: key }
  ]) await exercise({ config, failure: 'before' })
  const bad = [
    { task: { hidden: 'PRIVATE' } }, { task: key }, { task: 'a'.repeat(65536) },
    { header: 'fn main() {' }, { id: '../PRIVATE' }
  ].map(change => [{ ...lessons[0], ...change }])
  for (const rows of [[], [lessons[0], lessons[0]], ...bad]) await exercise({ rows, failure: 'before' })
})

test('reject transport failures, redirects, oversized or invalid UTF-8 and incomplete or multiple answers', async () => {
  const output = openai(raw).output
  const content = anthropic(raw).content
  const [candidate] = gemini(raw).candidates
  const invalidBytes = Buffer.from(JSON.stringify(openai(raw)))
  invalidBytes[invalidBytes.indexOf('PRIVATE')] = 255
  for (const response of [
    Error(key), new Response(key, { status: 500 }), Response.redirect('https://example.invalid/'),
    new Response('PRIVATE'), new Response('{"status":"incomplete",' + JSON.stringify(openai(raw)).slice(1)),
    new Response(invalidBytes),
    { ...openai(raw), extra: 'π'.repeat(33000) }, { ...openai(raw), error: key },
    { ...openai(raw), status: 'incomplete' }, { ...openai(raw), output: [...output, output[1]] },
    { ...openai(raw), output: [...output, { type: 'function_call' }] }
  ]) await exercise({ response, failure: 'after' })
  for (const change of [{ stop_reason: 'max_tokens' }, { content: [...content, { type: 'tool_use' }] }]) {
    await exercise({ config: { PROVIDER: 'anthropic' }, response: { ...anthropic(raw), ...change }, failure: 'after' })
  }
  for (const response of [
    { candidates: [candidate, candidate] }, { candidates: [{ ...candidate, finishReason: 'MAX_TOKENS' }] },
    { ...gemini(raw), promptFeedback: { blockReason: 'SAFETY' } }
  ]) await exercise({ config: { PROVIDER: 'gemini' }, response, failure: 'after' })
  await exercise({ failure: 'write' })
})

test('accept nested blocks, enforce per-program and serialized batch byte limits', async () => {
  const nested = programs[0].source.replace('n + 0',
    'let mut total = 0;\n    for i in 0..n {\n        if i > 2 { total = total + 1; }\n    }\n    total')
  const padded = nested.replace('total\n}', ' '.repeat(2048 - nested.length) + 'total\n}')
  const expected = [{ id: programs[0].id, source: padded }]
  await exercise({ response: openai(JSON.stringify({ programs: expected })), expected })
  const oversized = programs.slice(0, 8).map(({ id, source }) => ({
    id, source: source.replace('n +', '\t'.repeat(1900) + 'n +')
  }))
  await exercise({ config: { COUNT: '8' }, response: openai(JSON.stringify({ programs: oversized })), failure: 'after' })
})

test('reject invalid batches, extra fields, repeated keys and reflected credentials', async () => {
  const [{ id, source }] = programs
  for (const text of [
    '', 'PRIVATE', '[]', '{"programs":[]}', JSON.stringify({ ...JSON.parse(raw), private: 1 }),
    raw.replace('"id"', '"id":"wrong","\\u0069d"'), raw.replace('"id"', '"extra":true,"id"'),
    raw.replace(id, 'unknown'), raw.replace('n + 0', key), raw.replace('n + 0', '\\u0050RIVATE-fixture-key'),
    ...[null, '', 'x'.repeat(2049), source.replace('!pure', ''), source + '\nfn main() {}',
      source.replace('n + 0', 'test answer() == 1'), source.replace('n + 0', '} {'),
      source.replace('n + 0', 'x'.repeat(2048))].map(source => JSON.stringify({ programs: [{ id, source }] }))
  ]) await exercise({ response: openai(text), failure: 'after' })
  const repeated = [...programs.slice(0, 3), programs[1]]
  await exercise({ config: { COUNT: '4' }, response: openai(JSON.stringify({ programs: repeated })), failure: 'after' })
})

const plan = lessons.map(({ id, task, header }) => ({ id, task, header }))
const planFile = '/runner/temp/selected-lessons.json'

// Inspect the entire sequence, including whether any paid call started early.
async function planned({ rows = plan, count = '32', provider = 'openai', path = planFile,
  respond = (_, group) => group, reject = false } = {}) {
  const calls = [], writes = [], warnings = [], reads = []
  let active = 0, peak = 0, listed = false
  const attempt = run({
    PROVIDER: provider, COUNT: count, MODEL: 'teacher-1.2', TEACHER_KEY: key,
    LESSON_PLAN: path, GITHUB_OUTPUT: 'mock-output'
  }, {
    async read(file, encoding) {
      reads.push([file, encoding])
      if (rows instanceof Error) throw rows
      return typeof rows === 'string' ? rows : JSON.stringify(rows)
    },
    async list() { listed = true; return [] },
    async send(url, options) {
      const body = JSON.parse(options.body)
      const group = JSON.parse(body.input ?? body.messages?.[0].content ?? body.contents[0].parts[0].text)
      const index = calls.length
      calls.push({ group, body, url })
      peak = Math.max(peak, ++active)
      await Promise.resolve()
      active--
      const replies = respond(index, group.map(({ id }) => programs.find(item => item.id === id)))
      const packet = { openai, anthropic, gemini }[provider]
      return Response.json(packet(JSON.stringify({ programs: replies })))
    },
    async append(output, line) { writes.push({ output, line }) },
    warn(message) { warnings.push(message) }
  })
  if (reject) {
    await assert.rejects(attempt, error => !/PRIVATE|train_|source|batch=|\n/.test(error.message))
    assert.deepEqual(writes, [])
    assert.deepEqual(warnings, [])
  } else await attempt
  assert.equal(listed, false)
  if (path === planFile && ['1', '4', '8', '16', '32'].includes(count)) {
    assert.deepEqual(reads, [[planFile, 'utf8']])
  }
  assert.ok(peak <= 1)
  assert.ok(writes.length <= 1)
  for (const { url, body, group } of calls) {
    assert.doesNotMatch(url + JSON.stringify(body), /PRIVATE|cases|notes/)
    assert.equal(body.max_output_tokens ?? body.max_tokens ?? body.generationConfig.maxOutputTokens, 4096)
    assert.ok(group.length >= 1 && group.length <= 8)
  }
  let kept
  if (writes.length) {
    const [{ output, line }] = writes
    assert.equal(output, 'mock-output')
    assert.match(line, /^batch=[A-Za-z0-9+/]+=*\n$/)
    const value = line.slice(6, -1)
    assert.ok(value.length <= 110_000)
    kept = JSON.parse(Buffer.from(value, 'base64').toString())
    assert.deepEqual(Object.keys(kept), ['programs'])
    assert.doesNotMatch(JSON.stringify(kept), /PRIVATE/)
  }
  assert.doesNotMatch(warnings.join(''), /PRIVATE|train_|batch=|source|\n/)
  return { groups: calls.map(call => call.group), warnings, kept: kept?.programs }
}

test('respect the owner cap, plan order, token budgets and sequential request count', async () => {
  for (const [provider, count, sizes] of [
    ['openai', '1', [1]], ['anthropic', '4', [4]], ['gemini', '8', [8]],
    ['openai', '16', [8, 8]], ['gemini', '32', [8, 8, 8, 8]], ['anthropic', '32', [8, 8, 3]]
  ]) {
    const n = sizes.reduce((sum, size) => sum + size, 0)
    const rows = plan.slice(-n).reverse()
    const { groups, warnings, kept } = await planned({ rows, provider, count })
    assert.deepEqual(groups.map(group => group.length), sizes)
    assert.deepEqual(groups.flat(), rows)
    assert.deepEqual(warnings, [])
    assert.deepEqual(kept, programs.slice(-n).reverse())
  }
  assert.deepEqual(await planned({ rows: [] }), { groups: [], warnings: [], kept: undefined })
})

test('reject a missing, duplicate, over-budget or unsafe plan before spending', async () => {
  for (const options of [
    { rows: Error('PRIVATE missing') }, { path: '' }, { path: 'relative.json' },
    { path: 'https://example.invalid/' }, { count: '24' }, { count: '16' },
    { rows: [...plan, plan[0]] }, { rows: [...plan.slice(0, 31), plan[0]] },
    { rows: JSON.stringify(plan).replace('"id"', '"id":"wrong","\\u0069d"') },
    ...[{ task: key }, { task: 'x'.repeat(65536) }, { header: 'fn main() {' },
      { cases: ['PRIVATE'] }].map(change => ({ rows: [...plan.slice(0, 31), { ...plan[31], ...change }] }))
  ]) assert.deepEqual((await planned({ ...options, reject: true })).groups, [])
})

test('stop on the first failed group, keep only complete prior groups and never retry', async () => {
  for (const failure of [
    () => { throw Error('PRIVATE transport') }, group => group.slice(1),
    group => [programs[0], ...group.slice(1)], group => group.reverse(),
    group => [{ ...group[0], source: group[0].source.replace('n + 8', key) }, ...group.slice(1)]
  ]) {
    const result = await planned({ respond: (i, group) => i === 1 ? failure(group) : group })
    assert.equal(result.groups.length, 2)
    assert.deepEqual(result.kept, programs.slice(0, 8))
    assert.equal(result.warnings.length, 1)
    assert.match(result.warnings[0], /Partial.*8 of 32/)
  }
  const first = await planned({ respond: () => [], reject: true })
  assert.equal(first.groups.length, 1)
})

test('stop before exporting a combined batch too large for the next job', async () => {
  // Each group fits the 24 KiB limit, but tab escaping expands the cumulative JSON.
  const padded = programs.map(({ id, source }) => ({
    id, source: source.replace('n +', '\t'.repeat(1350) + 'n +')
  }))
  const result = await planned({ respond: i => padded.slice(i * 8, i * 8 + 8) })
  assert.equal(result.groups.length, 4)
  assert.deepEqual(result.kept, padded.slice(0, 24))
  assert.match(result.warnings[0], /Partial.*24 of 32/)
})
