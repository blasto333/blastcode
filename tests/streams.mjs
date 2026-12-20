// Each launch reads a new stream, including any newline from the last run.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { closeSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto streams-'))
const wasi = fileURLToPath(new URL('./wasi.mjs', import.meta.url))
const pantry = fileURLToPath(new URL('../examples/pantry.blasto', import.meta.url))
const checkList = fileURLToPath(new URL('../examples/check-list.blasto', import.meta.url))
const orders = fileURLToPath(new URL('../examples/market/orders.blasto', import.meta.url))
const expenses = fileURLToPath(new URL('../examples/expenses.blasto', import.meta.url))
const input = join(cwd, 'in')
const output = join(cwd, 'out')

function build(source, name, wasm) {
  const program = join(cwd, name + (wasm ? '.wasm' : process.platform === 'win32' ? '.exe' : ''))
  const target = wasm ? ['--target', 'wasm32-wasip1'] : []
  execFileSync(cli, ['build', source, '--release', ...target, '-o', program], { cwd, timeout: 60000 })
  const [cmd, ...prefix] = wasm ? [process.execPath, '--no-warnings', wasi, program] : [program]
  return (data, args = [], failure) => {
    // Use real files so WASI cannot stall on a pipe during the 1 MiB check.
    writeFileSync(input, data)
    const stdin = openSync(input, 'r')
    const stdout = openSync(output, 'w')
    try {
      const result = spawnSync(cmd, [...prefix, ...args], {
        cwd, timeout: 10000, stdio: [stdin, stdout, 'pipe'], encoding: 'utf8',
      })
      if (result.error) throw result.error
      if (failure) {
        assert.ok(result.status > 0, result.stderr)
        assert.match(result.stderr, failure)
        assert.doesNotMatch(result.stderr, /private-cart/)
      } else {
        assert.equal(result.status, 0, result.stderr)
      }
    } finally {
      closeSync(stdin)
      closeSync(stdout)
    }
    const bytes = readFileSync(output)
    if (failure) assert.equal(bytes.length, 0)
    return bytes
  }
}

try {
  writeFileSync(join(cwd, 'echo.blasto'), 'function main(@stdin text: string): void { console.log(text); }')
  writeFileSync(join(cwd, 'append.blasto'), `function main(@stdin text: string, update: boolean): void {
    let message = text;
    if (update) { message += "é"; }
    else { message = message + "é"; }
    console.log(message.bytes());
}`)
  const exact = 'é'.repeat(512 * 1024)
  for (const wasm of [false, true]) {
    const echo = build('echo.blasto', 'echo', wasm)
    for (const text of ['', '  Café\r\n🍵\0  \n', exact]) {
      assert.ok(echo(text).equals(Buffer.from(text + '\n')), 'preserve every input byte before the print newline')
    }
    echo(exact + 'x', [], /standard input/)
    echo(Buffer.concat([Buffer.from('private-cart'), Buffer.of(0xff)]), [], /standard input/)

    const append = build('append.blasto', 'append', wasm)
    for (const update of ['true', 'false']) {
      assert.equal(append(exact.slice(1), [update]).toString(), '1048576\n')
      append(exact.slice(1) + 'x', [update], /text result exceeds 1 MiB/)
    }

    const sum = build(expenses, 'expenses', wasm)
    assert.equal(sum('4\n5\n').toString(), '9\n')
    assert.equal(sum(' \r\n 0004 \r\n5').toString(), '9\n')
    assert.equal(sum('').toString(), '0\n')
    assert.equal(sum('4294967295\n1').toString(), '4294967296\n')
    for (const bad of ['private-cart', '-1', '+1', '4.99', '１２', '4294967296']) {
      sum('4\n' + bad + '\n5', [], /Check the amount on each line\./)
    }

    const orderTotal = build(orders, 'orders', wasm)
    const apples = '{"unitCents":125,"quantity":3}'
    const pears = '{"quantity":2,"unitCents":50}'
    assert.equal(orderTotal(apples + '\r\n \r\n' + pears).toString(), '475\n')
    assert.equal(orderTotal('').toString(), '0\n')
    assert.equal(orderTotal('{"unitCents":0,"quantity":3}\n').toString(), '0\n')
    // Two maximum orders need a wider sum than either individual subtotal.
    const big = '{"unitCents":65535,"quantity":65535}'
    assert.equal(orderTotal(big + '\n' + big).toString(), '8589672450\n')
    assert.equal(orderTotal(Array(1024).fill(apples).join('\n')).toString(), '384000\n')
    orderTotal((apples + '\n').repeat(1024), [], /list limit exceeded/)
    for (const bad of ['private-cart', '{}', '{"quantity":1,"quantity":2,"unitCents":2}',
      '{"unitCents":65536,"quantity":1}', '{"unitCents":1,"quantity":-1}']) {
      orderTotal(apples + '\n' + bad + '\n' + pears, [], /^Check the order on each line\.\r?\n$/)
    }

    const add = build(pantry, 'pantry', wasm)
    const saved = add('[]', ['Milk'])
    assert.equal(saved.toString(), '["Milk"]\n')
    assert.equal(add(saved, ['Milk']).toString(), '["Milk","Milk"]\n')
    add('["private-cart",', ['Milk'], /invalid JSON list at item 2: expected a string/)
    add('["Milk",7]', ['Bread'], /invalid JSON list at item 2: expected a string/)
    add('["private-cart","bad\\q"]', ['Bread'], /invalid JSON list at item 2: invalid string/)

    const copy = build(checkList, 'check-list', wasm)
    copy('["private-cart",7]', [], /^Check your list\.\r?\n$/)
    copy(JSON.stringify([...Array(1024).fill('private-cart'), 7]), [], /^Check your list\.\r?\n$/)
    copy(JSON.stringify(Array(1025).fill('private-cart')), [], /^Try a smaller list\.\r?\n$/)
    copy(exact + 'x', [], /standard input/)
    assert.equal(copy('["Tea"]').toString(), '["Tea"]\n')
  }
  console.log('Native and WASI programs preserve text, validate expenses and saved orders, enforce input limits and reopen the saved list.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
