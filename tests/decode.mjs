// Reopen a saved cart, check off its second item and save it again.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto reload-'))
const native = join(cwd, process.platform === 'win32' ? 'cart.exe' : 'cart')
const wasi = fileURLToPath(new URL('./wasi.mjs', import.meta.url))
const source = `interface Item { name: string; bought: boolean; }

function buy(saved: string): string {
    let cart: Item[] = JSON.parse(saved);
    if (cart.length > 1) {
        const second = cart[1];
        cart.set(1, { name: second.name, bought: true });
    }
    return JSON.stringify(cart);
}

function quantities(saved: string): string {
    let counts: u8[] = JSON.parse(saved);
    return JSON.stringify(counts);
}

function status(saved: string): string {
    if (const counts: u8[] = JSON.parse(saved)) {
        return JSON.stringify(counts.length);
    } else (const tooBig) {
        return tooBig ? "-2" : "-1";
    }
}

function reason(saved: string): string {
    let label = "ok";
    if (saved === "") {
        label = "blank";
    } else if (let cart: Item[] = JSON.parse(saved)) {
        cart.push({ name: "Milk", bought: false });
    } else (const overLimit) {
        label = overLimit ? "large" : "invalid";
    }
    return JSON.stringify(label);
}

function reload(saved: string, mode: string): string {
    if (mode === "guard") {
        if (const counts: u8[] = JSON.parse(saved)) { return JSON.stringify(counts); } else { return "null"; }
    } else if (mode === "status") {
        return status(saved);
    } else if (mode === "reason") {
        return reason(saved);
    } else {
        return mode === "numbers" ? quantities(saved) : buy(saved);
    }
}

function main(saved: string, mode: string): void {
    if (mode === "append") {
        if (let cart: Item[] = JSON.parse(saved)) {
            cart.push({ name: "Milk", bought: false });
            console.log(JSON.stringify(cart));
        } else {
            fail("Check the list.");
        }
    } else {
        console.log(reload(saved, mode));
    }
}`

function build(output, ...options) {
  execFileSync(cli, ['build', 'cart.blasto', '--release', ...options, '-o', output], { cwd, timeout: 60000 })
}

try {
  writeFileSync(join(cwd, 'cart.blasto'), source)
  build(native)
  build('cart.wasm', '--target', 'wasm32-wasip1')
  build('kit', '--emit=browser', '--function', 'reload')
  const { Blasto } = await import(pathToFileURL(join(cwd, 'kit/blasto.mjs')).href)
  const cart = await Blasto.load(new WebAssembly.Module(readFileSync(join(cwd, 'kit/program.wasm'))))

  function check(saved, expected, mode = 'buy') {
    assert.ok(Buffer.byteLength(saved) <= 4096)
    const invalid = expected instanceof RegExp
    let json
    if (mode === 'append') {
      // This command uses main, which the browser bundle never calls.
      if (!invalid) json = JSON.stringify(expected)
    } else if (invalid) {
      assert.throws(() => cart.reload(saved, mode), error => {
        assert.doesNotMatch(String(error), /private-cart/)
        return true
      })
    } else {
      json = cart.reload(saved, mode)
      assert.deepEqual(JSON.parse(json), expected)
    }
    for (const [cmd, ...prefix] of [[native], [process.execPath, '--no-warnings', wasi, 'cart.wasm']]) {
      const result = spawnSync(cmd, [...prefix, saved, mode], { cwd, encoding: 'utf8', timeout: 10000 })
      if (result.error) throw result.error
      if (invalid) {
        assert.ok(result.status > 0, result.stderr)
        assert.match(result.stderr, expected)
        assert.doesNotMatch(result.stderr, /private-cart/)
        assert.equal(result.stdout, '')
      } else {
        assert.equal(result.status, 0, result.stderr)
        assert.equal(result.stderr, '')
        assert.equal(result.stdout, json + '\n')
      }
    }
  }

  // Identify the bad item without printing a value or an unknown field name.
  check('{}', /invalid JSON list: expected '\['/)
  check('[] private-cart', /invalid JSON list: unexpected text after '\]'/)
  check('[{"name":"private-cart"}]', /invalid JSON list at item 1: missing field 'bought'/)
  check('[{"name":"Tea","bought":false,"private-cart":1}]', /invalid JSON list at item 1: unknown field/)
  check('[{"name":"private-cart","\\u006eame":"Tea","bought":true}]', /invalid JSON list at item 1: duplicate field 'name'/)
  check('[{"name":"Tea","bought":"private-cart"}]', /invalid JSON list at item 1: field 'bought' expected true or false/)
  check('[{"name":"Tea","bought":false},{"name":"private-cart"}]', /invalid JSON list at item 2: missing field 'bought'/)
  check('[1,"private-cart"]', /invalid JSON list at item 2: expected a whole number/, 'numbers')
  check('[256]', /invalid JSON list at item 1: number outside u8 range/, 'numbers')
  for (const saved of ['[1 2]', '[1']) {
    check(saved, /invalid JSON list at item 1: expected ',' or '\]'/, 'numbers')
  }

  const invalid = /invalid JSON list/
  for (const saved of [
    '[null]', '[{}]', '[{"name":"private-cart","bought":1}]', '[{"name":1,"bought":true}]',
    '[{"name":"private-cart","bought":true,}]', '[{"name":"Tea","bought":false},]',
    ...['\\ud800', '\\udc00', '\\ud800\\u0041', '\\q', '\n'].map(s => '[{"name":"' + s + '","bought":true}]'),
  ]) check(saved, invalid)
  for (const saved of ['[-1]', '[01]', '[1.0]', '[1e0]', '["1"]']) check(saved, invalid, 'numbers')
  const tooMany = JSON.stringify(Array(1025).fill(1))
  check(tooMany, /invalid JSON list at item 1025: list limit exceeded/, 'numbers')
  check('[{"name":"private-cart","bought":false "x":1}]', /invalid JSON list at item 1: expected ',' or '}'/)
  check('[{"name" "private-cart"}]', /invalid JSON list at item 1: expected ':' after the field name/)

  // A guarded read distinguishes a damaged list from a valid empty one.
  for (const saved of ['[1,2,', '[1,"private-cart"]', '[256]', '[1 2]', tooMany]) check(saved, null, 'guard')
  check('[]', [], 'guard')
  check('[2,5]', [2, 5], 'guard')
  check('[{"name":"private-cart"}]', /^Check the list\.\r?\n$/, 'append')
  check('[]', [{ name: 'Milk', bought: false }], 'append')

  // A malformed item fails before insertion, even at position 1,025.
  check(tooMany, -2, 'status')
  const badExtra = JSON.stringify([...Array(1024).fill(1), 256])
  check(badExtra, /invalid JSON list at item 1025: number outside u8 range/, 'numbers')
  check(badExtra, -1, 'status')
  check(JSON.stringify([...Array(1024).fill(1), 'private-cart']), -1, 'status')
  check(JSON.stringify([...Array(1025).fill(1), 'private-cart']), -2, 'status')
  check(JSON.stringify(Array(1024).fill(1)), 1024, 'status')
  for (const saved of ['[1,2,', '[1,"private-cart"]', '[256]', '[1 2]']) check(saved, -1, 'status')
  check('[]', 0, 'status')
  check('[{"name":"private-cart","bought":4}]', 'invalid', 'reason')
  check('[{"name":"private-cart"}]', 'invalid', 'reason')
  check('', 'blank', 'reason')
  check('[]', 'ok', 'reason')

  // After a trap, a fresh call must never see partial results from the last one.
  check('[]', [])
  check(' \n[{"bought":false,"\\u006eame":"Milk"}, {"name":"Milk","bought":false}]\t',
    [{ name: 'Milk', bought: false }, { name: 'Milk', bought: true }])
  check('[{"name":"Café \\"Tea\\"\\n\\ud83c\\udf75","bought":true}]', [{ name: 'Café "Tea"\n🍵', bought: true }])
  check(JSON.stringify(Array(1024).fill(1)), Array(1024).fill(1), 'numbers')
  console.log('Saved lists, invalid input and recovery match on native, WASI and browser builds.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
