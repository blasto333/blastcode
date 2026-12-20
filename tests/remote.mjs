// Linux CLI integration. Run the real embedded adapter with a synthetic fetch.
// Only the ordinary revision and WASI helpers can invoke the real Node binary.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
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
    if (wasi && fs.existsSync(__dirname + '/broken-wasi')) {
      process.stderr.write('PRIVATE invalid marker\n')
      process.exitCode = 74
      return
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
    const suggest = Object.keys(evidence).length === 1 &&
      evidence.signature === 'function total(price: u32, quantity: u32): u32'
    if (suggest) {
      if (options.body.includes('price + quantity')) record('function body disclosed')
    } else if (evidence.expression === '?body') {
      if (evidence.examples?.length !== 3) record('unexpected public examples')
    } else if (evidence.expression === 'price / quantity') {
      const { expr, got, want } = evidence.failure
      if (expr !== 'total(5, 0)' || got !== 'runtime error: division by zero' || want !== '0' ||
          /input\.rs|wasm\.|panicked|BLASTO_ARITHMETIC|backtrace/.test(options.body)) record('wrong crash evidence')
    } else if (evidence.failure?.expr !== 'total(5, 3)') record('wrong failure')
    if (fs.existsSync(__dirname + '/deny')) return new Response('PRIVATE ' + key, { status: 401 })
    const text = JSON.stringify(suggest ? { inputs: ['4, 2'] } : { replace: 'price * quantity' })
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
const cart = example('cart.blasto').replace('test(total(5, 3)', `function privateOrder(n: u32): u32 { return total(n, 2); }
test(privateOrder(763419) === 1526838);
test(total(5, 3)`)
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
    BLASTO_REMOTE_KEY: 'fixture-key-ambient', BLASTO_ALERT_TOKEN: 'fixture-key-alert', PRIVATE: 'PRIVATE' }
  for (const name of ['RUSTUP_HOME', 'CARGO_HOME', 'RUSTUP_TOOLCHAIN', 'TMPDIR']) {
    if (process.env[name]) env[name] = process.env[name]
  }
  if (args.includes('--configured')) {
    env.RUSTUP_HOME ??= join(env.HOME, '.rustup')
    env.HOME = cwd
  }
  if (missing) delete env[missing]
  writeFileSync(events, '')
  const result = spawnSync(cli, [...args, '--json'], {
    cwd, env, timeout: 90000, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe']
  })
  if (result.error) throw result.error
  assert.doesNotMatch(result.stdout + result.stderr, /fixture-key-|PRIVATE/)
  assert.equal(readFileSync(events, 'utf8'), call ? call + '\n' : '', result.stdout + result.stderr)
  assert.equal(result.status, failure ? 1 : 0, result.stdout + result.stderr)
  const json = JSON.parse(result.stdout)
  assert.equal(json.ok, !failure)
  if (failure) assert.equal(json.code, failure, result.stdout)
  return json
}

function checkArithmetic(path, hosted) {
  // A crash after a normal failure must be independently reproduced.
  const broken = cart.replace('price + quantity', 'price / quantity')
  writeFileSync(path, broken)
  const result = run(hosted, { call: 'openai' })
  assert.deepEqual(result.crash, {
    line: 9, expr: 'total(5, 0)', got: 'runtime error: division by zero', want: '0'
  })
  assert.equal(result.hidden_tests, 1)
  assert.equal(readFileSync(path, 'utf8'), broken)
  const badRunner = join(cwd, 'broken-wasi')
  writeFileSync(badRunner, '')
  run(hosted, { failure: 'runtime' })
  rmSync(badRunner)
  // Reject an indirect crash, a changed oracle, an uneditable let, another
  // crashing test and a failed checked cast, all before a provider request.
  for (const bad of [
    broken.replace('total(n, 2)', 'total(n, 0)'),
    broken.replace('total(5, 0) === 0', 'total(5, 0) === 2 - 2'),
    broken.replace('return price / quantity', 'const x = price / quantity; return x'),
    broken + '\ntest(total(8, 0) === 0);',
    broken.replace('price / quantity', 'u32(i64(quantity) - i64(price))')
  ]) {
    writeFileSync(path, bad)
    run(hosted, { failure: 'runtime' })
  }
  writeFileSync(path, broken.replace('price / quantity', 'price / unknown'))
  run(['fix', 'cart.blasto', '--function', 'total', ...remote('openai')], { failure: 'compile' })

  // A saved offline proposal still needs every test and the original answers.
  const reply = join(cwd, 'saved.json')
  function saved(program, replace, failure) {
    writeFileSync(path, program)
    const rev = createHash('sha256').update(program).digest('hex')
    writeFileSync(reply, JSON.stringify({ id: 'total.body', rev, replace }))
    const check = run([...fix, '--reply', reply, '--apply'], { failure })
    if (failure) {
      assert.equal(readFileSync(path, 'utf8'), program)
      assert.equal(existsSync(path + '.bak'), false)
    }
    return check
  }
  const small = example('cart.blasto').replace('price + quantity', 'price / quantity')
  saved(small, 'quantity * (price % 10)', 'hidden_regression')
  saved(small, 'price / quantity', 'runtime')
  saved(small + '\ntest(total(5, 3) === total(5, 3));', 'price * quantity', 'regression')
  const underflow = small.replace('price / quantity', 'price - quantity')
    .replace('test(total(5, 3) === 15);', 'test(total(3, 5) === 15);')
  const verified = saved(underflow, 'price * quantity')
  assert.equal(verified.crash.got, 'runtime error: subtraction overflow')
  assert.equal(verified.model_called, false)
  assert.equal(verified.applied, true)
  assert.equal(readFileSync(path, 'utf8'), underflow.replace('price - quantity', 'price * quantity'))
  assert.equal(readFileSync(path + '.bak', 'utf8'), underflow)
}

try {
  writeFileSync(join(cwd, 'node'), '#!' + process.execPath + '\n(' + shim.toString() + ')()\n', { mode: 0o700 })
  const path = join(cwd, 'cart.blasto')
  writeFileSync(path, cart)
  writeFileSync(join(cwd, 'quote.blasto'), quote)
  for (const [name, fn] of [['cart', 'total'], ['quote', 'quote']]) {
    writeFileSync(join(cwd, name + '.tests'), 'test(' + fn + '(906137, 2) === 1812274);\n')
  }
  for (const [provider, command] of [['openai', fix], ['anthropic', generate], ['gemini', fix]]) {
    const setup = spawnSync(cli, ['connect', 'ai', provider, 'demo'], {
      cwd, env: { HOME: cwd, ...keys }, encoding: 'utf8'
    })
    assert.equal(setup.status, 0, setup.stderr)
    assert.equal(readFileSync(join(cwd, '.blasto', 'ai'), 'utf8'), provider + '\ndemo\n')
    assert.equal(run([...command, '--configured'], { call: provider }).applied, false)
    const suggested = run(['suggest-tests', 'cart.blasto', '--function', 'total', '--configured'], { call: provider })
    assert.deepEqual(suggested.suggestions, ['test(total(4, 2) === ?);'])
    const json = run([...command, ...remote(provider)], { call: provider })
    assert.equal(json.replace, 'price * quantity')
    assert.equal(json.hidden_tests, 1)
    assert.equal(json.applied, false)
    assert.deepEqual(json.targets, ['native', 'wasm32-wasip1'])
  }
  assert.equal(readFileSync(path, 'utf8'), cart)
  assert.equal(readFileSync(join(cwd, 'quote.blasto'), 'utf8'), quote)
  const hosted = [...fix, ...remote('openai')]
  // Loops and mutation need a different repair contract. Stop before a call,
  // even when an unsupported statement occurs in another function.
  for (const body of ['for (let i = 0; i < 2; i++) {}', 'let n = 1; n = n + 1;']) {
    writeFileSync(path, cart.replace('return price + quantity', body + ' return price + quantity'))
    run(hosted, { failure: 'scope' })
    writeFileSync(join(cwd, 'quote.blasto'), quote + '\nfunction extra(): u8 {' + body + ' return 0; }')
    run([...generate, ...remote('anthropic')], { failure: 'scope' })
  }
  writeFileSync(join(cwd, 'quote.blasto'), quote)
  checkArithmetic(path, hosted)
  writeFileSync(path, cart)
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
