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
const source = `record Item { name: str, bought: bool }

fn buy(saved: str) -> str !pure {
    let mut cart: [Item] = json.decode(saved);
    if len(cart) > 1 {
        let second = cart[1];
        cart.set(1, Item(name: second.name, bought: true));
    }
    json.encode(cart)
}

fn quantities(saved: str) -> str !pure {
    let mut counts: [u8] = json.decode(saved);
    json.encode(counts)
}

fn status(saved: str) -> str !pure {
    if let counts: [u8] = json.decode(saved) {
        json.encode(len(counts))
    } else (too_big) {
        if too_big { "-2" } else { "-1" }
    }
}

fn reason(saved: str) -> str !pure {
    let mut label = "ok";
    if saved == "" {
        label = "blank";
    } else if let mut cart: [Item] = json.decode(saved) {
        cart.push(Item(name: "Milk", bought: false));
    } else (over_limit) {
        if over_limit { label = "large"; } else { label = "invalid"; }
    }
    json.encode(label)
}

fn reload(saved: str, mode: str) -> str !pure {
    if mode == "guard" {
        if let counts: [u8] = json.decode(saved) { json.encode(counts) } else { "null" }
    } else {
        if mode == "status" { status(saved) } else {
            if mode == "reason" { reason(saved) } else {
                if mode == "numbers" { quantities(saved) } else { buy(saved) }
            }
        }
    }
}

fn main(saved: str, mode: str) {
    if mode == "append" {
        if let mut cart: [Item] = json.decode(saved) {
            cart.push(Item(name: "Milk", bought: false));
            print(json.encode(cart))
        } else {
            fail("Check the list.");
        }
    } else {
        print(reload(saved, mode))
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

  // The first problem wins. A bad item at position 1,025 fails before
  // insertion. A valid extra item reaches the list limit.
  check(tooMany, -2, 'status')
  check(JSON.stringify([...Array(1024).fill(1), 256]), -1, 'status')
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
