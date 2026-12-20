// At most four sequential requests. Never compile, run or log generated code.
import { appendFile, readFile, readdir } from 'node:fs/promises'
import { isAbsolute } from 'node:path'
import { pathToFileURL } from 'node:url'

const limit = 64 * 1024
const tokens = 4096
const groupSize = 8
const prompt = `Write diverse, small Blasto training examples for the supplied lessons.
Return only JSON of the form {"programs":[{"id":"...","source":"..."}]}.
Use each supplied id exactly once, in order. Solve its task with a complete
pure numeric helper. Copy header exactly as the first line, including {
and put the closing } on its own line. Use LF line breaks and ASCII.
No main, tests, comments, other functions, calls, Markdown or explanation.
Use simple arithmetic, variables, conditions or bounded for loops as needed.
Use separate let bindings for each step. Enclose each else value in braces.
All tests use the input ranges in the task. Do not use while or external calls.
u32 is nonnegative. Avoid underflow and division by zero. End let and
assignment statements with a semicolon. End the function with the result
expression, without return or a final semicolon. A range excludes its end.

fn tickets(adults: u32, kids: u32) -> u32 !pure {
    let full = adults * 5;
    full + kids * 2
}

fn count_above(n: u32, cutoff: u32) -> u32 !pure {
    let mut count = 0;
    for i in 0..n {
        if i > cutoff {
            count = count + 1;
        }
    }
    count
}`

const object = properties => ({
  type: 'object', properties, required: Object.keys(properties), additionalProperties: false
})
const schema = object({
  programs: { type: 'array', items: object({ id: { type: 'string' }, source: { type: 'string' } }) }
})

function request(provider, model, key, input) {
  if (provider === 'openai') return {
    url: 'https://api.openai.com/v1/responses',
    headers: { Authorization: 'Bearer ' + key },
    payload: {
      model, instructions: prompt, input, store: false, max_output_tokens: tokens,
      text: { format: { type: 'json_schema', name: 'blasto_batch', strict: true, schema } }
    }
  }
  if (provider === 'anthropic') return {
    url: 'https://api.anthropic.com/v1/messages',
    headers: { 'x-api-key': key, 'anthropic-version': '2023-06-01' },
    payload: {
      model, system: prompt, messages: [{ role: 'user', content: input }], max_tokens: tokens,
      output_config: { format: { type: 'json_schema', schema } }
    }
  }
  if (provider === 'gemini') return {
    url: `https://generativelanguage.googleapis.com/v1beta/models/${model}:generateContent`,
    headers: { 'x-goog-api-key': key },
    payload: {
      systemInstruction: { parts: [{ text: prompt }] },
      contents: [{ role: 'user', parts: [{ text: input }] }],
      generationConfig: { responseMimeType: 'application/json', responseJsonSchema: schema, maxOutputTokens: tokens }
    }
  }
  throw Error()
}

// As in the CLI adapter, reject duplicate keys, including escaped spellings.
// Count object separators outside strings against surviving properties plus root.
function parse(raw) {
  let count = 0
  const value = JSON.parse(raw, function (_, item) {
    if (!Array.isArray(this)) count++
    return item
  })
  if (raw.replace(/"(?:[^"\\]|\\.)*"/g, '').split(':').length !== count) throw Error()
  return value
}

async function readReply(response) {
  if (response.status !== 200 || response.redirected) {
    await response.body?.cancel()
    throw Error()
  }
  const chunks = []
  let size = 0
  for await (const chunk of response.body) {
    size += chunk.byteLength
    if (size > limit) throw Error()
    chunks.push(chunk)
  }
  return parse(new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(chunks)))
}

function single(items) {
  if (!Array.isArray(items) || items.length !== 1) throw Error()
  return items[0]
}

// Require a single finished answer. Discard only provider-designated reasoning.
function answer(provider, data) {
  if (data.error || data.refusal || data.tool_calls || data.function_call) throw Error()
  if (provider === 'openai') {
    if (data.status !== 'completed' || data.incomplete_details) throw Error()
    const message = single(data.output.filter(item => {
      if (item.type !== 'reasoning') return true
      if (item.status != null && item.status !== 'completed') throw Error()
      return false
    }))
    if (message.type !== 'message' || message.role !== 'assistant' || message.status !== 'completed' ||
        message.refusal || message.tool_calls || message.function_call) throw Error()
    const part = single(message.content)
    if (part.type !== 'output_text') throw Error()
    return part.text
  }
  if (provider === 'anthropic') {
    if (data.type !== 'message' || data.role !== 'assistant' || data.stop_reason !== 'end_turn') throw Error()
    const part = single(data.content.filter(item =>
      !(item.type === 'thinking' && typeof item.thinking === 'string') &&
      !(item.type === 'redacted_thinking' && typeof item.data === 'string')))
    if (part.type !== 'text') throw Error()
    return part.text
  }
  const candidate = single(data.candidates)
  if (data.promptFeedback?.blockReason || candidate.finishReason !== 'STOP' ||
      candidate.content.role !== 'model') throw Error()
  return single(candidate.content.parts.filter(part => {
    if (typeof part.text !== 'string' || (part.thought !== undefined && typeof part.thought !== 'boolean') ||
        Object.keys(part).some(k => !['text', 'thought', 'thoughtSignature'].includes(k))) throw Error()
    return !part.thought
  })).text
}

async function select(count, plan, read, list) {
  // A supplied plan is the exact ordered selection. Never fall back if it is missing or invalid.
  const planned = plan !== undefined
  if (planned && !isAbsolute(plan)) throw Error()
  const lessons = parse(await read(planned ? plan : new URL('./lessons.json', import.meta.url), 'utf8'))
  if (!Array.isArray(lessons) || (planned ? lessons.length > count : !lessons.length)) throw Error()
  const generated = new Set(planned ? [] : await list(new URL('./generated/', import.meta.url)).catch(error => {
    if (error.code === 'ENOENT') return []
    throw error
  }))
  const ids = new Set()
  const selected = []
  for (const lesson of lessons) {
    const { id, task, header } = lesson
    if ((planned && Object.keys(lesson).length !== 3) ||
        typeof id !== 'string' || !/^[a-z][a-z0-9_]{0,63}$/.test(id) || ids.has(id) ||
        typeof task !== 'string' || !task.isWellFormed() || !task.trim() ||
        typeof header !== 'string' || !header.startsWith(`fn ${id}(`) ||
        !/^fn \w+\(\w+: u32(?:, \w+: u32)*\) -> u32 !pure \{$/.test(header)) throw Error()
    ids.add(id)
    if (selected.length < count && !generated.has(id + '.json')) selected.push({ id, task, header })
  }
  return selected
}

function prepare(lessons, provider, model, key) {
  // Validate even the last group before paying for the first one.
  const groups = []
  for (let start = 0; start < lessons.length; start += groupSize) {
    const group = lessons.slice(start, start + groupSize)
    const { url, headers, payload } = request(provider, model, key, JSON.stringify(group))
    const body = JSON.stringify(payload)
    if (Buffer.byteLength(body) > limit || body.includes(key) || url.includes(key)) throw Error()
    groups.push({ group, url, headers, body })
  }
  return groups
}

// Only screen the shape here. The separate review step owns correctness.
function batch(raw, lessons, key) {
  if (typeof raw !== 'string') throw Error()
  const result = parse(raw)
  if (Object.keys(result).length !== 1 || !Array.isArray(result.programs) ||
      result.programs.length !== lessons.length) throw Error()
  for (const [i, item] of result.programs.entries()) {
    const { id, source } = item
    const { header } = lessons[i]
    if (Object.keys(item).length !== 2 || id !== lessons[i].id || typeof source !== 'string' ||
        Buffer.byteLength(source) > 2048 || !source.startsWith(header + '\n') ||
        !/\n}\n?$/.test(source)) throw Error()
    const body = source.slice(header.length, source.lastIndexOf('}'))
    if (!body.trim() || /[^\w \t\n()+*\/%!<>=&|.:;,{}-]|\/\/|\b(?:fn|main|test|print|fail)\b/.test(body)) throw Error()
    let depth = 0
    for (const c of body) {
      if (c === '{') depth++
      if (c === '}' && --depth < 0) throw Error()
    }
    if (depth !== 0) throw Error()
  }
  // Check after both layers of JSON decoding, before crossing the job boundary.
  const json = JSON.stringify(result)
  if (Buffer.byteLength(json) > 24 * 1024 || json.includes(key) ||
      Buffer.from(json).toString('base64').includes(key)) throw Error()
  return result.programs
}

export async function run(env, {
  send = fetch, read = readFile, list = readdir, append = appendFile, warn = console.warn
} = {}) {
  let diagnostic = 'Invalid teacher configuration or lessons.'
  try {
    const { PROVIDER: provider, MODEL: model, COUNT: count, TEACHER_KEY: key, GITHUB_OUTPUT: output } = env
    if (!['1', '4', '8', '16', '32'].includes(count)) throw Error()
    const lessons = await select(Number(count), env.LESSON_PLAN, read, list)
    if (!lessons.length) return
    if (!output || !model || model.length > 128 ||
        !/^[A-Za-z0-9][\w-]*(?:\.[\w-]+)*$/.test(model) || !key || !/^[\w.-]{1,1024}$/.test(key)) throw Error()
    const groups = prepare(lessons, provider, model, key)
    diagnostic = 'Teacher request failed or returned an invalid or incomplete response.'
    let programs = [], encoded
    for (const { group, url, headers, body } of groups) {
      try {
        const response = await send(url, {
          method: 'POST', redirect: 'error', credentials: 'omit', signal: AbortSignal.timeout(60000),
          headers: { 'Content-Type': 'application/json', 'Accept-Encoding': 'identity', ...headers }, body
        })
        const next = programs.concat(batch(answer(provider, await readReply(response)), group, key))
        // Keep each accepted prefix safe for a single environment variable.
        const value = Buffer.from(JSON.stringify({ programs: next })).toString('base64')
        if (value.length > 110_000 || value.includes(key)) throw Error()
        programs = next
        encoded = value
      } catch {
        if (!programs.length) throw Error()
        warn(`::warning::Partial teacher batch. Kept ${programs.length} of ${lessons.length} programs. Stopped without retrying.`)
        break
      }
    }
    diagnostic = 'Could not write the teacher batch.'
    await append(output, 'batch=' + encoded + '\n')
  } catch {
    throw Error(diagnostic)
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  run(process.env).catch(error => {
    process.stderr.write(error.message + '\n')
    process.exitCode = 1
  })
}
