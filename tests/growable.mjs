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
const source = `interface Item { name: string; bought: boolean; }

function edit(name: string, count: u32, check: u32, remove: u32): string {
    let cart: Item[] = [];
    for (let i = 0; i < count; i++) {
        cart.push({ name: name, bought: false });
    }
    cart.set(check, { name: name, bought: true });
    cart.remove(remove);
    return JSON.stringify(cart);
}

function lookup(count: u32, position: i64, strict: boolean): string {
    let items: string[] = [];
    for (let i = 0; i < count; i++) { items.push(JSON.stringify(i)); }
    if (strict) {
        return items[u32(position)];
    } else {
        if (const index = u32(position)) {
            if (const item = items[index]) { return item; } else { return "Missing"; }
        } else {
            return "Invalid position";
        }
    }
}

function update(name: string, count: u32, position: u32, remove: u32): string {
    let items: string[] = [];
    for (let i = 0; i < count; i++) { items.push(name); }
    let added = false;
    let changed = false;
    let removed = false;
    if (items.tryPush("Tea")) { added = true; } else {}
    if (items.trySet(position, [name, "!"].join(""))) { changed = true; } else {}
    if (items.tryRemove(remove)) {
        removed = true;
        items.push(name);
    } else {}
    const status = JSON.stringify([added, changed, removed]);
    return [status, " ", JSON.stringify(items.length), " ", items[0]].join("");
}

function shop(mode: string, name: string, count: u32, position: i64, remove: u32): string {
    if (mode === "edit") { return edit(name, count, u32(position), remove); }
    else {
        return mode === "update" ? update(name, count, u32(position), remove) : lookup(count, position, mode === "strict");
    }
}

function main(mode: string, name: string, count: u32, position: i64, remove: u32): void {
    console.log(shop(mode, name, count, position, remove));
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
    [['edit', 'Milk', 2, 2n, 0], /list index out of bounds/],
    [['edit', 'Milk', 2, 0n, 2], /list index out of bounds/],
    [['edit', 'Milk', 1025, 1n, 0], /list limit exceeded/],
    [['edit', 'é'.repeat(513), 1024, 1n, 0], /list text limit exceeded/],
    [['strict', '', 2, 2n, 0], /list index out of bounds/],
    [['strict', '', 2, -1n, 0], /integer out of range for u32/],
  ]) {
    checkCommands(args, failure)
    assert.throws(() => cart.shop(...args))
  }

  // Distinguish a missing item from a number that cannot be a position.
  for (const [count, position, expected] of [
    [0, 0n, 'Missing'],
    [2, 2n, 'Missing'],
    [2, -1n, 'Invalid position'],
    [2, 4294967296n, 'Invalid position'],
    [2, 4294967295n, 'Missing'],
    [2, 1n, '1'],
  ]) {
    const args = ['guard', '', count, position, 0]
    assert.equal(cart.shop(...args), expected)
    checkCommands(args, expected)
  }

  // Each result reports push, set, remove, the final count and the first item.
  // A successful removal immediately reuses the freed slot and text budget.
  const large = 'é'.repeat(1024) // 512 copies take exactly 1 MiB.
  for (const [args, expected] of [
    [['update', 'Milk', 1, 0n, 1], '[true,true,true] 2 Milk!'],
    [['update', 'Milk', 1, 2n, 4294967295], '[true,false,false] 2 Milk'],
    [['update', 'Milk', 1024, 0n, 1], '[false,true,true] 1024 Milk!'],
    [['update', large, 512, 0n, 1], '[false,false,true] 512 ' + large],
  ]) {
    assert.equal(cart.shop(...args), expected)
    checkCommands(args, expected)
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
    const args = ['edit', name, count, BigInt(check), remove]
    const json = cart.shop(...args)
    assert.deepEqual(JSON.parse(json), expected)
    checkCommands(args, json)
  }
  console.log('Growable lists match on native, WASI and browser builds. Bounds and recovery passed.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
