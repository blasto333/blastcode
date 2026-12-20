// Separate an agent's local model request from running tests. Only the
// replay commands get a compiler toolchain. Neither endpoint runs a model.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { existsSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'

const cli = resolve(process.argv[2])
const run = promisify(execFile)
const source = readFileSync(new URL('../examples/cart.blasto', import.meta.url), 'utf8') + '\n// PRIVATE-FIXTURE\n'
const cwd = mkdtempSync(join(tmpdir(), 'blasto propose-'))
const cart = join(cwd, 'cart.blasto')
const report = join(cwd, 'request.json')
const reply = join(cwd, 'reply.json')
const replay = ['replay', cart, '--function', 'total', '--json']
if (process.argv[3] === '--isolate') replay.push('--isolate')
const calls = []
const fix = 'price * quantity'
let replace = fix
let duringRequest
const server = createServer(async (req, res) => {
  let raw = ''
  for await (const chunk of req) raw += chunk
  calls.push({ method: req.method, url: req.url, raw })
  duringRequest?.()
  const message = { role: 'assistant', content: JSON.stringify({ replace }) }
  res.writeHead(200, { 'Content-Type': 'application/json' })
  res.end(JSON.stringify(req.url === '/api/chat'
    ? { message, done: true } : { choices: [{ message, finish_reason: 'stop' }] }))
})

try {
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  symlinkSync(process.execPath, join(cwd, 'node'))
  writeFileSync(cart, source)
  const options = { cwd, timeout: 125000 }
  const original = (await run(cli, replay, options)).stdout
  const request = JSON.parse(original)
  const { id, rev, signature, expression, failure } = request
  const base = ['propose', cart, '--request', report, '--model', 'demo', '--port', String(server.address().port)]
  const normal = [...base, '--function', 'total']

  async function propose({ data = original, code = source, args = normal, provider = 'ollama',
    reject = false, contact = true, edit } = {}) {
    const input = typeof data === 'string' ? data : JSON.stringify(data)
    writeFileSync(cart, code)
    writeFileSync(report, input)
    const change = edit === report ? ' \n' : '// PRIVATE-EDIT\n'
    duringRequest = edit && (() => writeFileSync(edit, (edit === cart ? code : input) + change))
    calls.length = 0
    const flags = provider === 'ollama' ? [] : ['--provider', provider]
    const result = await run(cli, [...args, ...flags, '--json'], {
      cwd, timeout: 15000, env: { PATH: cwd, HOME: cwd }
    }).catch(error => {
      if (!reject || error.code !== 1 || !error.stdout) throw error
      return error
    })
    const output = JSON.parse(result.stdout)
    assert.equal(calls.length, contact ? 1 : 0)
    if (contact) {
      const [{ method, url, raw }] = calls
      assert.equal(method, 'POST')
      assert.equal(url, provider === 'ollama' ? '/api/chat' : '/v1/chat/completions')
      assert.ok(!raw.includes('PRIVATE-') && !raw.includes(cwd) && !raw.includes(rev))
      const body = JSON.parse(raw)
      assert.equal(body.model, 'demo')
      assert.deepEqual(JSON.parse(body.messages[1].content), { signature, expression, failure })
    }
    if (reject) {
      assert.equal(output.ok, false, result.stdout)
      assert.ok(output.code && !('replace' in output))
    } else {
      assert.deepEqual(output, { id, rev, replace })
    }
    assert.equal(readFileSync(cart, 'utf8'), code + (edit === cart ? change : ''))
    assert.equal(readFileSync(report, 'utf8'), input + (edit === report ? change : ''))
    assert.ok(!existsSync(cart + '.bak'))
    return result.stdout
  }

  for (const provider of ['ollama', 'openai']) {
    writeFileSync(reply, await propose({ provider }))
    const result = JSON.parse((await run(cli, [...replay, '--reply', reply], options)).stdout)
    assert.equal(result.ok, true)
    assert.equal(result.applied, false)
    assert.deepEqual(result.targets, ['native', 'wasm32-wasip1'])
  }

  const refused = { reject: true, contact: false }
  assert.ok(original.startsWith('{'))
  for (const data of [
    { ...request, private: 'PRIVATE-TEST' },
    // Insert one duplicate field at the root, leaving the nested object unchanged.
    '{"schema":1,' + original.slice(1),
    { ...request, signature: signature.replace('u32', 'u8') },
    { ...request, expression: 'price' },
    { ...request, failure: { ...failure, expr: 'total(2, 7)' } },
    { ...request, failure: { ...failure, want: '33' } },
    { ...request, failure: { ...failure, got: 'PRIVATE-RESULT' } },
    { ...request, failure: { ...failure, got: '4294967296' } },
    { ...request, failure: { ...failure, got: '-1' } },
    { ...request, failure: { ...failure, got: failure.want } },
  ]) await propose({ ...refused, data })
  await propose({ ...refused, code: source + '// changed revision\n' })
  for (const args of [base, [...normal, '--apply'], [...normal, '--remote', 'openai']]) {
    await propose({ ...refused, args })
  }

  // A real report can describe a kind of helper that propose does not support.
  const nonNumeric = 'function total(open: boolean): u32 { return 0; }\ntest(total(true) === 1);\nfunction main(): void {}\n'
  writeFileSync(cart, nonNumeric)
  const boolReport = (await run(cli, replay, options)).stdout
  await propose({ ...refused, data: boolReport, code: nonNumeric })

  // A valid expression can still be wrong. Only replay checks the answer.
  replace = '15'
  writeFileSync(reply, await propose())
  await assert.rejects(run(cli, [...replay, '--reply', reply], options),
    error => error.code === 1 && JSON.parse(error.stdout).code === 'regression')
  for (replace of ['console.log(price);', 'price * quantity; } test(1 === 1); function extra(): u32 { return 0', '"text"']) await propose({ reject: true })
  replace = fix
  for (const edit of [cart, report]) await propose({ reject: true, edit })
  console.log('Local proposals checked with both adapters, stale reports and independent replay.')
} finally {
  server.close()
  rmSync(cwd, { recursive: true, force: true })
}
