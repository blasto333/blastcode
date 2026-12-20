// Verify held-out cases against saved replies and a local Ollama fixture.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { once } from 'node:events'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'

const cli = resolve(process.argv[2])
const example = file => readFileSync(new URL('../examples/' + file, import.meta.url), 'utf8')
const root = mkdtempSync(join(tmpdir(), 'blasto hidden-'))
const price = 30738671
const privateName = 'private-basket-criteria.tests'
const privateValues = [privateName, String(price), String(price * 4), String(price * 7)]
// All visible quantities are below four. The extra cases distinguish these formulas.
const overfit = 'price * (quantity % 4)'
let onRequest
const server = createServer(async (req, res) => {
  let body = ''
  for await (const chunk of req) body += chunk
  const replace = onRequest({ url: req.url, headers: req.headers, body })
  res.writeHead(200, { 'Content-Type': 'application/json' })
  res.end(JSON.stringify({ message: { role: 'assistant', content: JSON.stringify({ replace }) }, done: true }))
})

async function exercise(command, name, file, replyFile) {
  const source = example(file)
  const saved = JSON.parse(example(replyFile))
  const call = q => command === 'fix' ? `total(${price}, ${q})` : `quote(${q}, ${price})`
  const suite = [4, 7].map(q => `test(${call(q)} === ${price * q});\n`).join('')

  async function run({ text = source, cases = suite, replace = saved.replace, model = false,
    apply = false, change = false, clean = false, failure, calls = model ? 1 : 0 } = {}) {
    const cwd = mkdtempSync(join(root, command + '-'))
    const program = join(cwd, 'program.blasto')
    const hidden = join(cwd, privateName)
    const backup = program + '.bak'
    const requests = []
    writeFileSync(program, text)
    writeFileSync(hidden, cases)
    onRequest = request => {
      requests.push(request)
      // Even an edit preserving every answer invalidates the verification.
      if (change) writeFileSync(hidden, cases + '\n')
      return replace
    }
    const args = [command, 'program.blasto', '--function', name, '--hidden-tests', hidden, '--json']
    if (apply) args.push('--apply')
    if (model) {
      args.push('--model', 'fixture', '--port', String(server.address().port))
    } else {
      writeFileSync(join(cwd, 'reply.json'), JSON.stringify({ ...saved, replace }))
      args.push('--reply', 'reply.json')
    }

    const result = await promisify(execFile)(cli, args, { cwd, timeout: 90000 }).catch(error => error)
    for (const data of [result.stdout, result.stderr, JSON.stringify(requests)]) {
      assert.ok(privateValues.every(value => !data.includes(value)), 'held-out data leaked')
    }
    assert.equal(requests.length, calls, `${command} model calls`)
    if (calls) {
      const context = JSON.parse(JSON.parse(requests[0].body).messages[1].content)
      if (command === 'generate') assert.equal(context.examples.length, 3)
      else assert.equal(context.failure.expr, 'total(5, 3)')
    }

    const applied = apply && !failure && !clean
    assert.equal(readFileSync(program, 'utf8'), applied ? text.replace('price + quantity', replace) : text)
    assert.equal(existsSync(backup), applied)
    if (applied) assert.equal(readFileSync(backup, 'utf8'), text)
    assert.equal(readFileSync(hidden, 'utf8'), change ? cases + '\n' : cases)

    const json = JSON.parse(result.stdout)
    assert.equal(result.code ?? 0, failure ? 1 : 0, result.stdout)
    assert.equal(json.ok, !failure, result.stdout)
    if (failure) {
      assert.equal(json.code, failure, result.stdout)
    } else {
      assert.equal(json.tests, 3)
      assert.equal(json.hidden_tests, 2)
      assert.equal(json.applied, applied)
      if (clean) assert.equal(json.status, 'clean')
      else assert.equal(json.rev, saved.rev)
    }
  }

  const apply = command === 'fix'
  await run({ apply, cases: suite.padEnd(16 * 1024) })
  await run({ model: true })
  // An entire private rule stays local, including its first failing input.
  const range = 'test.each(4, 6, q => ' + call('q') + ' === 0);'
  await run({ model: true, cases: range, apply, failure: 'hidden_regression' })
  await run({ model: true, cases: range.replace('4, 6', '0, 257'), calls: 0, failure: 'hidden_tests' })
  if (apply) {
    const text = source + '\ntest.each(0, 255, p => total(p, 0) === 0);\n'
    await run({ text, cases: range, model: true, calls: 0, failure: 'hidden_tests' })
    await run({ cases: 'test.each(0, 2, p => total(p, 0) === 0);' })
  }
  await run({ apply, replace: overfit, failure: 'hidden_regression' })
  await run({ apply, model: true, replace: overfit, failure: 'hidden_regression' })
  await run({ apply, model: true, change: true, failure: 'stale' })

  for (const cases of [
    '', '// no cases\n', suite.padEnd(16 * 1024 + 1),
    `test(${call(4)} ===);\n`,
    `test(${call('2 + 2')} === ${price * 4});\n`,
    `test(${call(4)} === ${price} * 4);\n`,
    `test(other(${price}) === ${price});\n`,
    suite + 'function extra(): u32 { return 7; }\n',
    suite + 'interface Note { body: string; }\n',
  ]) {
    await run({ cases, apply, model: true, calls: 0, failure: 'hidden_tests' })
  }

  if (apply) {
    const clean = { model: true, calls: 0, apply, clean: true }
    await run({ ...clean, text: source.replace('price + quantity', saved.replace) })
    await run({ ...clean, text: source.replace('price + quantity', overfit), failure: 'hidden_regression' })
  }
}

try {
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  await exercise('fix', 'total', 'cart.blasto', 'repair/cart-reply.json')
  await exercise('generate', 'quote', 'generation/quote.blasto', 'generation/reply.json')
  console.log('Hidden tests passed for saved and model replies, privacy, stale inputs and safe application.')
} finally {
  server.close()
  rmSync(root, { recursive: true, force: true })
}
