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

fn reload(saved: str, numbers: bool) -> str !pure {
    if numbers { quantities(saved) } else { buy(saved) }
}

fn main(saved: str, numbers: bool) { print(reload(saved, numbers)) }`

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

  function check(saved, expected, numbers = false) {
    assert.ok(Buffer.byteLength(saved) <= 4096)
    const invalid = expected instanceof RegExp
    let json
    if (invalid) {
      assert.throws(() => cart.reload(saved, numbers))
    } else {
      json = cart.reload(saved, numbers)
      assert.deepEqual(JSON.parse(json), expected)
    }
    for (const [cmd, ...prefix] of [[native], [process.execPath, '--no-warnings', wasi, 'cart.wasm']]) {
      const result = spawnSync(cmd, [...prefix, saved, String(numbers)], { cwd, encoding: 'utf8', timeout: 10000 })
      if (result.error) throw result.error
      if (invalid) {
        assert.ok(result.status > 0, result.stderr)
        assert.match(result.stderr, expected)
        assert.doesNotMatch(result.stderr, /private-cart/)
        assert.equal(result.stdout, '')
      } else {
        assert.equal(result.status, 0, result.stderr)
        assert.equal(result.stdout, json + '\n')
      }
    }
  }

  const invalid = /invalid JSON list/
  for (const saved of [
    '{}', '[] null', '[null]', '[{}]', '[{"name":"private-cart"}]',
    '[{"name":"private-cart","bought":false,"extra":1}]',
    '[{"name":"private-cart","\\u006eame":"Tea","bought":true}]',
    '[{"name":"private-cart","bought":1}]', '[{"name":1,"bought":true}]',
    '[{"name":"private-cart","bought":true,}]', '[{"name":"Tea","bought":false},]',
    ...['\\ud800', '\\udc00', '\\ud800\\u0041', '\\q', '\n'].map(s => '[{"name":"' + s + '","bought":true}]'),
  ]) check(saved, invalid)
  for (const saved of ['[-1]', '[256]', '[01]', '[1.0]', '[1e0]', '["1"]']) check(saved, invalid, true)
  check(JSON.stringify(Array(1025).fill(1)), /list limit exceeded|invalid JSON list/, true)

  // After a trap, a fresh call must never see partial results from the last one.
  check('[]', [])
  check(' \n[{"bought":false,"\\u006eame":"Milk"}, {"name":"Milk","bought":false}]\t',
    [{ name: 'Milk', bought: false }, { name: 'Milk', bought: true }])
  check('[{"name":"Café \\"Tea\\"\\n\\ud83c\\udf75","bought":true}]', [{ name: 'Café "Tea"\n🍵', bought: true }])
  check(JSON.stringify(Array(1024).fill(1)), Array(1024).fill(1), true)
  console.log('Saved lists, invalid input and recovery match on native, WASI and browser builds.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
