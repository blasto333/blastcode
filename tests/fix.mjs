// Run the real compiler and verifier against synthetic loopback chat endpoints.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { existsSync, linkSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'

const cli = resolve(process.argv[2])
const example = file => readFileSync(new URL('../examples/' + file, import.meta.url), 'utf8')
const source = example('cart.blasto')
const quote = example('generation/quote.blasto')
const saved = example('repair/cart-reply.json')
const fix = 'price * quantity'
const cwd = mkdtempSync(join(tmpdir(), 'blasto fix-'))
const cart = join(cwd, 'cart.blasto')
const backup = cart + '.bak'
const calls = []
let replace = fix
let concurrentEdit = false
const server = createServer(async (req, res) => {
  let body = ''
  for await (const chunk of req) body += chunk
  calls.push({ method: req.method, url: req.url, body: JSON.parse(body) })
  if (concurrentEdit) writeFileSync(cart, source + '// external edit\n')
  const message = { role: 'assistant', content: JSON.stringify({ replace }) }
  res.writeHead(200, { 'Content-Type': 'application/json' })
  res.end(JSON.stringify(req.url === '/api/chat'
    ? { message, done: true } : { choices: [{ message, finish_reason: 'stop' }] }))
})

async function run(command, provider, failure) {
  calls.length = 0
  const args = [...command, '--json']
  if (provider) args.push('--model', 'fixture', '--provider', provider, '--port', String(server.address().port))
  const result = await promisify(execFile)(cli, args, { cwd, timeout: 90000 }).catch(error => {
    if (!failure || !error.stdout) throw error
    return error
  })
  const json = JSON.parse(result.stdout)
  assert.equal(json.ok, !failure, result.stdout)
  if (failure) {
    assert.ok(result.code > 0)
    assert.equal(json.code, failure, result.stdout)
  }
  const expected = provider && failure !== 'scope' && json.status !== 'clean'
  assert.equal(calls.length, expected ? 1 : 0)
  if (expected) {
    const [{ method, url, body }] = calls
    assert.equal(method, 'POST')
    assert.equal(url, provider === 'ollama' ? '/api/chat' : '/v1/chat/completions')
    assert.equal(body.model, 'fixture')
    const context = JSON.parse(body.messages[1].content)
    if (args[0] === 'generate') assert.deepEqual(context.examples, json.examples)
    else assert.deepEqual(context.failure, { line: 6, expr: 'total(5, 3)', got: '8', want: '15' })
  }
  return json
}

try {
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  writeFileSync(cart, source)
  writeFileSync(join(cwd, 'cart-reply.json'), saved)
  const preview = ['fix', 'cart.blasto']
  const apply = [...preview, '--apply']
  const offline = await run([...preview, '--reply', 'cart-reply.json'])
  assert.deepEqual(offline, { ...JSON.parse(saved), expression: 'price + quantity', ok: true,
    status: 'verified', tests: 3, targets: ['native', 'wasm32-wasip1'], applied: false, model_called: false })
  assert.equal(readFileSync(cart, 'utf8'), source)
  const live = await run(preview, 'ollama')
  assert.deepEqual(live, { ...offline, model_called: true })
  assert.equal(readFileSync(cart, 'utf8'), source)
  assert.ok(!existsSync(backup))

  replace = '15' // Passes the disclosed case but fails the other two.
  await run(apply, 'openai', 'regression')
  assert.equal(readFileSync(cart, 'utf8'), source)
  assert.ok(!existsSync(backup))
  replace = fix
  concurrentEdit = true
  await run(apply, 'ollama', 'stale')
  assert.equal(readFileSync(cart, 'utf8'), source + '// external edit\n')
  assert.ok(!existsSync(backup))

  concurrentEdit = false
  writeFileSync(cart, source)
  writeFileSync(backup, 'existing backup')
  await run([...apply, '--reply', 'cart-reply.json'], null, 'io')
  assert.equal(readFileSync(backup, 'utf8'), 'existing backup')
  assert.equal(readFileSync(cart, 'utf8'), source)
  rmSync(backup)
  const alias = join(cwd, 'alias.blasto')
  linkSync(cart, alias)
  assert.deepEqual(await run(apply, 'openai'), { ...live, applied: true })
  // A later write to the old file must leave both the backup and fix intact.
  writeFileSync(alias, '// external edit\n')
  assert.equal(readFileSync(backup, 'utf8'), source)
  const fixed = source.replace('price + quantity', fix)
  assert.equal(readFileSync(cart, 'utf8'), fixed)
  assert.deepEqual(await run(apply, 'ollama'),
    { ok: true, status: 'clean', tests: 3, applied: false, model_called: false })
  assert.equal(readFileSync(cart, 'utf8'), fixed)
  assert.equal(readFileSync(backup, 'utf8'), source)

  // Reject both explicit and implicit namespaced targets before a model call,
  // Docker startup, reading a saved reply or changing the source.
  const qualified = source.replaceAll('total(', 'cart.total(')
  const target = ['--function', 'cart.total']
  const file = 'qualified.blasto'
  const hole = 'hole.blasto'
  const isolated = ['--isolate', '--reply', 'missing.json']
  writeFileSync(join(cwd, file), qualified)
  writeFileSync(join(cwd, hole), qualified.replace('price + quantity', '?body'))
  for (const args of [
    ['fix', file, '--apply'],
    ['fix', file, '--apply', ...target],
    ['generate', hole, ...target],
    ['suggest-tests', file, ...target],
  ]) {
    const denied = await run(args, 'ollama', 'scope')
    assert.match(denied.message, /without a namespace/)
  }
  await run(['fix', file, ...target, ...isolated], null, 'scope')
  await run(['generate', hole, ...target, ...isolated], null, 'scope')
  await run(['replay', file, ...target], null, 'scope')
  await assert.rejects(promisify(execFile)(cli, [
    'serve', file, '--live-hotfix', ...target, '--reply', 'missing.json', '--hidden-tests', 'missing.tests'
  ], { cwd, timeout: 10000 }), error => error.code === 1 && error.stderr.includes('without a namespace'))
  assert.equal(readFileSync(join(cwd, file), 'utf8'), qualified)
  assert.ok(!existsSync(join(cwd, file + '.bak')))

  // The same short name can still be selected explicitly in a mixed file.
  writeFileSync(join(cwd, file), source + '\nfunction cart.total(n: u32): u32 { return n; }\n')
  await run(['fix', file], 'ollama', 'scope')
  const selected = await run(['fix', file, '--function', 'total'], 'ollama')
  assert.equal(selected.id, 'total.body')

  replace = JSON.parse(example('generation/reply.json')).replace
  const path = join(cwd, 'quote.blasto')
  writeFileSync(path, quote)
  const generated = await run(['generate', 'quote.blasto', '--function', 'quote'], 'ollama')
  assert.equal(generated.replace, replace)
  assert.equal(generated.tests, 3)
  assert.deepEqual(generated.targets, offline.targets)
  assert.equal(generated.applied, false)
  assert.equal(readFileSync(path, 'utf8'), quote)
  assert.ok(!existsSync(path + '.bak'))
  console.log('Fix and generation checks passed with loopback Ollama and OpenAI-compatible fixtures.')
} finally {
  server.close()
  rmSync(cwd, { recursive: true, force: true })
}
