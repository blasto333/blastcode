// Linux CLI integration. Run the real embedded adapter with a synthetic fetch.
// Only the ordinary revision and WASI helpers can invoke the real Node binary.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

// Installed as a CommonJS executable in a private directory ahead of Node.
function shim() {
  const fs = require('node:fs')
  const args = process.argv.slice(2)
  const record = event => fs.appendFileSync(__dirname + '/events', event + '\n')
  const [type, flag, script, separator, mode, model] = args
  const hosted = type === '--input-type=commonjs' && flag === '-e' && separator === '--' &&
    args.length === 6 && /^remote-(openai|anthropic|gemini)$/.test(mode) && model === 'demo'
  if (args.some(arg => arg.includes('fixture-key-'))) record('credential in argv')
  if (Object.keys(process.env).some(k => !hosted || k !== 'BLASTO_REMOTE_KEY')) record('unexpected environment')
  if (!hosted) {
    const revision = separator === '--' && ['request', 'verify'].includes(args[6])
    const wasi = type === '--no-warnings' && args[3]?.includes("require('node:wasi')")
    if (!revision && !wasi) {
      record('unexpected Node invocation')
      process.exit(125)
    }
    const child = require('node:child_process').spawnSync(process.execPath, args, { stdio: 'inherit' })
    process.exitCode = child.status ?? 125
    return
  }
  const provider = mode.slice('remote-'.length)
  const key = process.env.BLASTO_REMOTE_KEY
  if (key !== 'fixture-key-' + provider) record('wrong credential')
  process.argv = [process.execPath, mode, model]
  async function fetch(url, options) {
    record(provider)
    if (/fixture-key-|privateOrder|763419|763421|1526838|906137|1812274|PRIVATE|\.tests|\.blasto/.test(
      url + options.body)) record('private evidence disclosed')
    const body = JSON.parse(options.body)
    const evidence = JSON.parse(body.input ?? body.messages?.[0].content ?? body.contents[0].parts[0].text)
    if (evidence.expression === '?body') {
      if (evidence.examples?.length !== 3) record('unexpected public examples')
    } else if (evidence.failure?.expr !== 'total(5, 3)') record('wrong failure')
    if (fs.existsSync(__dirname + '/deny')) return new Response('PRIVATE ' + key, { status: 401 })
    const text = JSON.stringify({ replace: 'price * quantity' })
    if (provider === 'openai') return Response.json({ status: 'completed', output: [{
      type: 'message', role: 'assistant', status: 'completed', content: [{ type: 'output_text', text }]
    }] })
    if (provider === 'anthropic') return Response.json({ type: 'message', role: 'assistant',
      stop_reason: 'end_turn', content: [{ type: 'text', text }] })
    return Response.json({ candidates: [{ finishReason: 'STOP', content: { role: 'model', parts: [{ text }] } }] })
  }
  require('node:vm').runInNewContext(script, { process, Buffer, TextDecoder, AbortSignal, fetch })
}

const cli = resolve(process.argv[2])
const example = name => readFileSync(new URL('../examples/' + name, import.meta.url), 'utf8')
// An earlier indirect failure also passes after repair, but must stay private.
const cart = example('cart.blasto').replace('test total(5, 3)', `fn privateOrder(n: u32) -> u32 !pure { total(n, 2) }
test privateOrder(763419) == 1526838
test total(5, 3)`)
const quote = example('generation/quote.blasto')
const cwd = mkdtempSync(join(tmpdir(), 'blasto-hosted-'))
const events = join(cwd, 'events')
const keys = { OPENAI_API_KEY: 'fixture-key-openai', ANTHROPIC_API_KEY: 'fixture-key-anthropic',
  GEMINI_API_KEY: 'fixture-key-gemini' }
const fix = ['fix', 'cart.blasto', '--function', 'total', '--hidden-tests', 'cart.tests']
const generate = ['generate', 'quote.blasto', '--function', 'quote', '--hidden-tests', 'quote.tests']
const remote = provider => ['--remote', provider, '--model', 'demo']

function run(args, { failure, call, missing } = {}) {
  const env = { PATH: cwd + ':' + process.env.PATH, HOME: process.env.HOME, ...keys,
    BLASTO_REMOTE_KEY: 'fixture-key-ambient', PRIVATE: 'PRIVATE' }
  for (const name of ['RUSTUP_HOME', 'CARGO_HOME', 'RUSTUP_TOOLCHAIN']) {
    if (process.env[name]) env[name] = process.env[name]
  }
  if (missing) delete env[missing]
  writeFileSync(events, '')
  const result = spawnSync(cli, [...args, '--json'], {
    cwd, env, timeout: 90000, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe']
  })
  if (result.error) throw result.error
  assert.doesNotMatch(result.stdout + result.stderr, /fixture-key-|PRIVATE/)
  assert.equal(readFileSync(events, 'utf8'), call ? call + '\n' : '')
  assert.equal(result.status, failure ? 1 : 0, result.stdout + result.stderr)
  const json = JSON.parse(result.stdout)
  assert.equal(json.ok, !failure)
  if (failure) assert.equal(json.code, failure, result.stdout)
  return json
}

try {
  writeFileSync(join(cwd, 'node'), '#!' + process.execPath + '\n(' + shim.toString() + ')()\n', { mode: 0o700 })
  const path = join(cwd, 'cart.blasto')
  writeFileSync(path, cart)
  writeFileSync(join(cwd, 'quote.blasto'), quote)
  for (const [name, fn] of [['cart', 'total'], ['quote', 'quote']]) {
    writeFileSync(join(cwd, name + '.tests'), 'test ' + fn + '(906137, 2) == 1812274\n')
  }
  for (const [provider, command] of [['openai', fix], ['anthropic', generate], ['gemini', fix]]) {
    const json = run([...command, ...remote(provider)], { call: provider })
    assert.equal(json.replace, 'price * quantity')
    assert.equal(json.hidden_tests, 1)
    assert.equal(json.applied, false)
    assert.deepEqual(json.targets, ['native', 'wasm32-wasip1'])
  }
  assert.equal(readFileSync(path, 'utf8'), cart)
  assert.equal(readFileSync(join(cwd, 'quote.blasto'), 'utf8'), quote)
  const hosted = [...fix, ...remote('openai')]
  run(hosted, { missing: 'OPENAI_API_KEY', failure: 'model' })
  for (const extra of [['--isolate'], ['--provider', 'openai'], ['--port', '1234'],
    ['--reply', 'saved.json'], ['--remote', 'gemini']]) run([...hosted, ...extra], { failure: 'usage' })
  run([...generate, '--remote', 'openai'], { failure: 'usage' })
  run([...fix, ...remote('unknown')], { failure: 'usage' })
  writeFileSync(join(cwd, 'deny'), '')
  run(hosted, { call: 'openai', failure: 'model' })
  writeFileSync(path, cart.replace('price + quantity', 'price + // PRIVATE\n quantity'))
  run(hosted, { failure: 'scope' })
  writeFileSync(path, cart.replace('price + quantity', 'price * quantity'))
  assert.equal(run(hosted).model_called, false)
  console.log('Hosted CLI checks passed using offline OpenAI, Anthropic and Gemini responses.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
