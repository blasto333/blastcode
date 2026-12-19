// Run the same shopping list as a native program, a WASI command and a browser helper.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto groceries-'))
const native = join(cwd, process.platform === 'win32' ? 'cart.exe' : 'cart')
const wasi = fileURLToPath(new URL('./wasi.mjs', import.meta.url))
const source = `record Item { name: str, bought: bool }

fn shop(name: str, count: u32, check: u32, remove: u32) -> str !pure {
    let mut cart: [Item] = [];
    for i in 0..count {
        cart.push(Item(name: name, bought: false));
    }
    cart.set(check, Item(name: name, bought: true));
    cart.remove(remove);
    json.encode(cart)
}

fn main(name: str, count: u32, check: u32, remove: u32) {
    print(shop(name, count, check, remove))
}`

function build(output, ...options) {
  execFileSync(cli, ['build', 'cart.blasto', '--release', ...options, '-o', output], { cwd, timeout: 60000 })
}

function checkCommands(args, expected) {
  for (const [command, ...prefix] of [[native], [process.execPath, '--no-warnings', wasi, 'cart.wasm']]) {
    const result = spawnSync(command, [...prefix, ...args.map(String)], { cwd, encoding: 'utf8', timeout: 10000 })
    if (result.error) throw result.error
    if (expected instanceof RegExp) {
      assert.ok(result.status > 0, result.stderr)
      assert.match(result.stderr, expected)
      assert.equal(result.stdout, '')
    } else {
      assert.equal(result.status, 0, result.stderr)
      assert.equal(result.stdout, expected + '\n')
    }
  }
}

try {
  writeFileSync(join(cwd, 'cart.blasto'), source)
  build(native)
  build('cart.wasm', '--target', 'wasm32-wasip1')
  build('kit', '--emit=browser', '--function', 'shop')
  const { Blasto } = await import(pathToFileURL(join(cwd, 'kit/blasto.mjs')).href)
  const cart = await Blasto.load(new WebAssembly.Module(readFileSync(join(cwd, 'kit/program.wasm'))))

  for (const [args, failure] of [
    [['Milk', 2, 2, 0], /list index out of bounds/],
    [['Milk', 2, 0, 2], /list index out of bounds/],
    [['Milk', 1025, 1, 0], /list limit exceeded/],
    [['é'.repeat(513), 1024, 1, 0], /list text limit exceeded/],
  ]) {
    checkCommands(args, failure)
    assert.throws(() => cart.shop(...args))
  }

  // A failed call must leave the next call with a fresh list.
  for (const [name, count, check, remove] of [
    ['Milk', 1, 0, 0],
    ['Tea "☕" /\n', 3, 1, 0],
    ['Milk', 3, 1, 2],
    ['Milk', 1024, 1023, 0],
  ]) {
    const expected = Array.from({ length: count }, (_, i) => ({ name, bought: i === check }))
    expected.splice(remove, 1)
    const args = [name, count, check, remove]
    const json = cart.shop(...args)
    assert.deepEqual(JSON.parse(json), expected)
    checkCommands(args, json)
  }
  console.log('Growable lists match on native, WASI and browser builds. Bounds and recovery passed.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
