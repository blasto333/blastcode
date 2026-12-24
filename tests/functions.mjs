// Exercise user functions and the same Rust library on three targets.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto functions-'))
const example = file => fileURLToPath(new URL('../examples/' + file + '.blasto', import.meta.url))
const source = (name, text) => writeFileSync(join(cwd, name), text)
const run = (args, success = true, input = '') => {
  const r = spawnSync(cli, args, { cwd, encoding: 'utf8', input, timeout: 60000 })
  if (r.error) throw r.error
  assert.equal(r.status, success ? 0 : 1, args.join(' ') + '\n' + r.stdout + r.stderr)
  return r.stdout
}

try {
  // Run the examples agents actually receive, even outside a Blasto project.
  const catalog = JSON.parse(run(['doc', '--builtins', '--json']))
  const help = run(['doc', '--builtins'])
  assert.equal(catalog.schema, 'blasto.builtins.v1')
  const expected = {
    'html.escape': 'Tea &amp; milk', 'html.template': '<p>Tea</p>',
    'JSON.parse': '3', 'JSON.stringify': '[4,3,2]', 'array.length': '3',
    'array.parallelMap': '[2,4,6]', 'array.map': '[2,4,6]', 'array.filter': '[2,3]', 'array.reduce': '6', 'array.includes': 'true',
    'array.some': 'true', 'array.every': 'false', 'array.find': '2',
    'scalar.toString': '42',
    'array.findLast': '0', 'array.slice': 'Milk, Bread', 'array.at': 'Tea',
    'array.all': 'true', 'array.any': 'true', 'array.chunk': '[[1,2],[3]]', 'array.contains': 'true', 'array.flatMap': 'a,b,c',
    'array.indexOf': '1', 'array.reverse': '[3,2,1]', 'array.sort': '[1,9,10]', 'array.sortBy': '[3,2,1]',
    'array.unique': '[1,2]', 'array.zip': 'Tea $4, Milk $3',
    'string.contains': 'true', 'string.indexOf': '5', 'string.padEnd': 'Tea...', 'string.padStart': '007',
    'string.replace': 'Milk, Tea', 'string.toLower': 'tea', 'string.toUpper': 'TEA', 'string.trimEnd': 'Tea', 'string.trimStart': 'Tea',
    'string.length': '4', 'string.charAt': 'é', 'string.substr': 'fé',
    'Math.abs': '3', 'Math.clamp': '10', 'Math.max': '7', 'Math.min': '4',
    'string.bytes': '5', 'string.chars': '4', 'string.includes': 'true', 'string.endsWith': 'true',
    'array.join': 'Tea time', 'string.toLowerCase': 'tea', 'string.repeat': 'HiHi', 'string.replaceAll': 'Coffee',
    'string.slice': 'fé', 'string.split': '2', 'string.startsWith': 'true',
    'string.stripPrefix': 'tea', 'string.stripSuffix': 'Iced', 'string.trim': 'Tea', 'string.toUpperCase': 'TEA',
    'float': '2.5', 'Math.ceil': '3', 'Math.floor': '2', 'Math.round': '3', 'Math.sqrt': '2.5', 'Math.trunc': '-2',
    'Bytes.from': '2', 'Bytes.fromBase64': '2', 'Bytes.fromBase64Url': '2', 'Bytes.fromHex': '2', 'Bytes.fromString': '5',
    'Bytes.toBase64': 'SGk=', 'Bytes.toBase64Url': 'SGk', 'Bytes.toHex': '4869', 'Bytes.toString': 'Tea',
    'bytes.length': '3', 'bytes.slice': '5465',
    'Map.delete': '0', 'Map.get': '0', 'Map.has': 'false', 'Map.keys': '', 'Map.set': '1', 'Map.size': '0', 'Map.values': '[]',
    'Set.add': '1', 'Set.delete': '1', 'Set.has': 'true', 'Set.size': '2', 'Set.values': 'Milk, Tea',
  }
  assert.deepEqual(catalog.functions.map(f => f.name), Object.keys(expected).sort())
  const lines = catalog.functions.map(({ name, example }) => {
    assert.ok(help.includes(example), name)
    if (name === 'JSON.parse') return example + ' console.log(prices.length);'
    if (name === 'string.split') return example + ' console.log(items.length);'
    // These examples change a map or set, so print how many items are left.
    const changed = /^const (\w+) = new (?:Map|Set)/.exec(example)
    if (changed) return `if (true) { ${example} console.log(${changed[1]}.size); }`
    return 'console.log(' + example + ');'
  })
  source('catalog.blasto', 'function main(): void {\n' + lines.join('\n') + '\n}')
  const output = catalog.functions.map(f => expected[f.name] + '\n').join('')
  assert.equal(run(['run', 'catalog.blasto']), output)
  const nativeOnly = catalog.functions.findIndex(f => f.name === 'array.parallelMap')
  const portable = lines.filter((_, i) => i !== nativeOnly)
  const rejected = spawnSync(cli, ['build', 'catalog.blasto', '--target', 'wasm32-wasip1', '-o', 'catalog.wasm'],
    { cwd, encoding: 'utf8', timeout: 60000 })
  assert.equal(rejected.status, 1)
  assert.match(rejected.stderr, /parallelMap.*native/)
  source('portable.blasto', 'function main(): void {\n' + portable.join('\n') + '\n}')
  run(['build', 'portable.blasto', '--target', 'wasm32-wasip1', '-o', 'catalog.wasm'])
  const wasi = fileURLToPath(new URL('./wasi.mjs', import.meta.url))
  const wasm = spawnSync(process.execPath, ['--no-warnings', wasi, 'catalog.wasm'], { cwd, encoding: 'utf8', timeout: 10000 })
  assert.equal(wasm.status, 0, wasm.stderr)
  assert.equal(wasm.stdout, catalog.functions.filter((_, i) => i !== nativeOnly).map(f => expected[f.name] + '\n').join(''))

  // Only run the exact reviewed correction. Never execute arbitrary suggestions.
  const original = `function main(name: string): void {
    const clean: string = name.strip()
    let seats: u32 = 2;
    seats += 1;
    const vip: boolean = clean.startsWith("A");
    console.log(clean.to_ascii_uppercase(), " ", seats, " ", vip);
}`
  const corrected = `function main(name: string): void {
    const clean: string = name.trim();
    let seats: u32 = 2;
    seats += 1;
    const vip: boolean = clean.startsWith("A");
    console.log(clean.toUpperCase(), " ", seats, " ", vip);
}`
  source('guest.blasto', original)
  const preview = JSON.parse(run(['check', 'guest.blasto', '--json', '--suggest', '--save-as', 'copy.blasto'], false))
  assert.equal(preview.saved_copy, 'copy.blasto')
  assert.equal(preview.edits.length, 3)
  assert.equal(readFileSync(join(cwd, 'guest.blasto'), 'utf8'), original)
  assert.equal(readFileSync(join(cwd, 'copy.blasto'), 'utf8'), corrected)
  run(['build', 'copy.blasto', '--release', '--target', 'wasm32-wasip1', '-o', 'guest.wasm'])
  for (const [value, expected] of [[' Ana ', 'ANA 3 true\n'], [' Zoë ', 'ZOë 3 false\n']]) {
    assert.equal(run(['run', 'copy.blasto', '--release', '--', value]), expected)
    const result = spawnSync(process.execPath, ['--no-warnings', wasi, 'guest.wasm', value], { cwd, encoding: 'utf8', timeout: 10000 })
    assert.equal(result.status, 0, result.stderr)
    assert.equal(result.stdout, expected)
  }

  // An overflow in a later argument must not leave half a line in the output.
  source('line.blasto', 'function main(n: u32): void { console.log("Gate ", n, " open=", n > 0, " {}"); }')
  assert.equal(run(['run', 'line.blasto', '--', '7']), 'Gate 7 open=true {}\n')
  run(['build', 'line.blasto', '--target', 'wasm32-wasip1', '-o', 'line.wasm'])
  const line = spawnSync(process.execPath, ['--no-warnings', wasi, 'line.wasm', '7'], { cwd, encoding: 'utf8', timeout: 10000 })
  assert.equal(line.status, 0, line.stderr)
  assert.equal(line.stdout, 'Gate 7 open=true {}\n')
  source('line.blasto', 'function main(n: u32): void { console.log("📚 + ", n + 1); }')
  const failed = spawnSync(cli, ['run', 'line.blasto', '--release', '--', '4294967295'], { cwd, encoding: 'utf8', timeout: 60000 })
  assert.ifError(failed.error)
  assert.ok(failed.status > 0)
  assert.equal(failed.stderr.trim(), 'addition overflow in main at line 1, column 53')
  assert.equal(failed.stdout, '')

  function checkCalculation(name, cases) {
    const native = join(cwd, process.platform === 'win32' ? name + '.exe' : name)
    const wasm = name + '.wasm'
    run(['build', name + '.blasto', '--release', '-o', native])
    run(['build', name + '.blasto', '--release', '--target', 'wasm32-wasip1', '-o', wasm])
    for (const [command, ...prefix] of [[native], [process.execPath, '--no-warnings', wasi, wasm]]) {
      for (const [args, status, expected] of cases) {
        const result = spawnSync(command, [...prefix, ...args], { cwd, encoding: 'utf8', timeout: 10000 })
        assert.ifError(result.error)
        assert.doesNotMatch(result.stderr, /input\.rs|private-|\.blasto/)
        if (status === 1) assert.ok(result.status > 0, result.stderr)
        else assert.equal(result.status, status, result.stderr)
        assert.equal(result.stdout.replaceAll('\r\n', '\n'), status === 0 ? expected + '\n' : '')
        assert.equal(result.stderr.split(/\r?\n/)[0], status === 0 ? '' : expected)
      }
    }
  }

  // The inventory total must point to the failing delivery in the imported
  // helper, with or without the shared string and integer implementation of +.
  source('private-stock.blasto', `export function restock(stock: u8, morning: u8, evening: u8): u8 {
    return stock // + 9
        + morning + evening;
}`.replaceAll('\n', '\r\n'))
  for (const label of ['', '"📚 + " + ']) {
    source('inventory.blasto', `import { restock } from "./private-stock.blasto";
function main(stock: u8, morning: u8, evening: u8): void {
    console.log(${label}restock(stock, morning, evening)${label ? '.toString()' : ''});
}`)
    checkCalculation('inventory', [
      [['250', '3', '2'], 0, label ? '📚 + 255' : '255'],
      [['251', '3', '2'], 1, 'addition overflow in restock at line 3, column 19'],
      [['253', '3', '2'], 1, 'addition overflow in restock at line 3, column 9'],
      [['253', '3'], 2, 'expected argument evening: u8'],
      [['253', '3', 'private-input'], 2, 'expected argument evening: u8'],
    ])
  }

  // The same two deliveries as separate updates. Joining text selects the
  // shared += method even for the integers in the imported helper.
  source('private-stock.blasto', `export function restock(apples: u8, morning: u8, evening: u8): u8 {
    let total = apples;
    total += morning;
    total += evening;
    return total;
}`.replaceAll('\n', '\r\n'))
  for (const label of ['', 'let label = "Apples"; label += ": ";']) {
    source('deliveries.blasto', `import { restock } from "./private-stock.blasto";
function main(apples: u8, morning: u8, evening: u8): void {
    ${label}
    console.log(${label ? 'label, ' : ''}restock(apples, morning, evening));
}`)
    checkCalculation('deliveries', [
      [['3', '3', '2'], 0, label ? 'Apples: 8' : '8'],
      [['250', '3', '2'], 0, label ? 'Apples: 255' : '255'],
      [['253', '3', '2'], 1, 'addition overflow in restock at line 3, column 11'],
      [['251', '3', '2'], 1, 'addition overflow in restock at line 4, column 11'],
      [['253', '3'], 2, 'expected argument evening: u8'],
      [['253', '3', 'private-input'], 2, 'expected argument evening: u8'],
    ])
  }

  // A skipped loop evaluates neither addition. On entry the right side
  // must succeed before the counter can be updated.
  source('countup.blasto', `function main(start: i8, a: i8, b: i8): void {
    let rounds = 0;
    for (let n = start; n < 0; n // += 1
        += a + b) { rounds++; }
    console.log(rounds);
}`)
  checkCalculation('countup', [
    [['-8', '1', '1'], 0, '4'],
    [['0', '127', '1'], 0, '0'],
    [['-128', '1', '-2'], 1, 'addition overflow in main at line 4, column 9'],
    [['-8', '127', '1'], 1, 'addition overflow in main at line 4, column 14'],
  ])

  // Point to the ++ before or after the name, in the imported file.
  source('private-stock.blasto', `export function addTwo(apples: u8): u8 {
    let total = apples;
    total++;
    ++total;
    return total;
}`.replaceAll('\n', '\r\n'))
  source('basket.blasto', `import { addTwo } from "./private-stock.blasto";
function main(apples: u8): void {
    console.log(addTwo(apples));
}`)
  checkCalculation('basket', [
    [['3'], 0, '5'],
    [['253'], 0, '255'],
    [['254'], 1, 'addition overflow in addTwo at line 4, column 5'],
    [['255'], 1, 'addition overflow in addTwo at line 3, column 10'],
    [[], 2, 'expected argument apples: u8'],
    [['private-input'], 2, 'expected argument apples: u8'],
  ])

  // A continue on the last turn must still run the signed counter update.
  for (const [step, column] of [['n++', 10], ['++n', 9]]) {
    source('increment.blasto', `function main(start: i8, stop: i8): void {
    let rounds = 0;
    for (let n = start; n <= stop; // ++
        ${step}) {
        if (n === stop) continue;
        rounds++;
    }
    console.log(rounds);
}`)
    checkCalculation('increment', [
      [['-2', '0'], 0, '2'],
      [['127', '126'], 0, '0'],
      [['127', '127'], 1, `addition overflow in main at line 4, column ${column}`],
    ])
  }

  // Only the attempt to take an apple from an empty basket fails.
  source('private-stock.blasto', `export function removeTwo(apples: u8): u8 {
    let total = apples;
    total--;
    --total;
    return total;
}`.replaceAll('\n', '\r\n'))
  source('remove.blasto', `import { removeTwo } from "./private-stock.blasto";
function main(apples: u8): void {
    console.log(removeTwo(apples));
}`)
  checkCalculation('remove', [
    [['3'], 0, '1'],
    [['2'], 0, '0'],
    [['1'], 1, 'subtraction overflow in removeTwo at line 4, column 5'],
    [['0'], 1, 'subtraction overflow in removeTwo at line 3, column 10'],
    [[], 2, 'expected argument apples: u8'],
    [[''], 2, 'expected argument apples: u8'],
    [['private-input'], 2, 'expected argument apples: u8'],
  ])

  // A skipped loop and an early break both skip the --. Continue still runs it.
  for (const [step, column] of [['n--', 10], ['--n', 9]]) {
    source('decrement.blasto', `function main(start: i8, stop: i8, leave: boolean): void {
    let rounds = 0;
    for (let n = start; n >= stop; // --
        ${step}) {
        if (leave) break;
        if (n === stop) continue;
        rounds++;
    }
    console.log(rounds);
}`)
    checkCalculation('decrement', [
      [['2', '0', 'false'], 0, '2'],
      [['-128', '-127', 'false'], 0, '0'],
      [['-128', '-128', 'true'], 0, '0'],
      [['-128', '-128', 'false'], 1, `subtraction overflow in main at line 4, column ${column}`],
    ])
  }

  // Stock can reach zero. Point to the first sale that exceeds what is left.
  source('private-stock.blasto', `export function inStock(apples: u8, morning: u8, evening: u8): u8 {
    let left = apples;
    left -= morning;
    left -= evening;
    return left;
}`.replaceAll('\n', '\r\n'))
  source('sales.blasto', `import { inStock } from "./private-stock.blasto";
function main(apples: u8, morning: u8, evening: u8): void {
    console.log(inStock(apples, morning, evening));
}`)
  checkCalculation('sales', [
    [['8', '3', '2'], 0, '3'],
    [['5', '3', '2'], 0, '0'],
    [['0', '0', '0'], 0, '0'],
    [['2', '3', '2'], 1, 'subtraction overflow in inStock at line 3, column 10'],
    [['4', '3', '2'], 1, 'subtraction overflow in inStock at line 4, column 10'],
    [['2', '3'], 2, 'expected argument evening: u8'],
    [['2', '3', 'private-input'], 2, 'expected argument evening: u8'],
  ])

  // A signed loop can overflow at -= or in the subtraction on its right.
  source('countdown.blasto', `function main(start: i8, a: i8, b: i8): void {
    let rounds = 0;
    for (let n = start; n > 0; n // -= 1
        -= a - b) { rounds++; }
    console.log(rounds);
}`)
  checkCalculation('countdown', [
    [['8', '5', '3'], 0, '4'],
    [['0', '-128', '1'], 0, '0'],
    [['127', '1', '2'], 1, 'subtraction overflow in main at line 4, column 9'],
    [['8', '-128', '1'], 1, 'subtraction overflow in main at line 4, column 14'],
  ])

  // Evaluate left to right. Only the slash that divides by zero should be reported.
  source('private-packing.blasto', `export function crates(apples: u32, perBag: u32, perCrate: u32): u32 {
    return apples / perBag / perCrate;
}`.replaceAll('\n', '\r\n'))
  source('packing.blasto', `import { crates } from "./private-packing.blasto";
function main(apples: u32, perBag: u32, perCrate: u32): void {
    console.log(crates(apples, perBag, perCrate));
}`)
  checkCalculation('packing', [
    [['25', '3', '4'], 0, '2'],
    [['0', '3', '4'], 0, '0'],
    [['25', '0', '4'], 1, 'division by zero in crates at line 2, column 19'],
    [['25', '3', '0'], 1, 'division by zero in crates at line 2, column 28'],
    [['25', '0', '0'], 1, 'division by zero in crates at line 2, column 19'],
    [['25', '0'], 2, 'expected argument perCrate: u32'],
    [['25', '0', 'private-input'], 2, 'expected argument perCrate: u32'],
  ])

  // A zero bag size and a zero crate size fail at different updates.
  source('private-packing.blasto', `export function crates(apples: u32, perBag: u32, perCrate: u32): u32 {
    let total = apples;
    total /= perBag;
    total /= perCrate;
    return total;
}`.replaceAll('\n', '\r\n'))
  checkCalculation('packing', [
    [['25', '3', '4'], 0, '2'],
    [['0', '3', '4'], 0, '0'],
    [['25', '0', '4'], 1, 'division by zero in crates at line 3, column 11'],
    [['25', '3', '0'], 1, 'division by zero in crates at line 4, column 11'],
    [['25', '0', '0'], 1, 'division by zero in crates at line 3, column 11'],
    [['25', '0'], 2, 'expected argument perCrate: u32'],
    [['25', '0', 'private-input'], 2, 'expected argument perCrate: u32'],
  ])

  // A loss of 128 fits in i8. Reversing it does not.
  source('private-stock.blasto', `export function reverse(change: i8): i8 {
    return -change;
}`.replaceAll('\n', '\r\n'))
  source('reverse.blasto', `import { reverse } from "./private-stock.blasto";
function main(change: i8): void {
    console.log(reverse(change));
}`)
  checkCalculation('reverse', [
    [['-6'], 0, '6'],
    [['0'], 0, '0'],
    [['127'], 0, '-127'],
    [['-127'], 0, '127'],
    [['-128'], 1, 'negation overflow in reverse at line 2, column 12'],
    [[], 2, 'expected argument change: i8'],
    [[''], 2, 'expected argument change: i8'],
    [['private-input'], 2, 'expected argument change: i8'],
    [['-129'], 2, 'expected argument change: i8'],
    [['-128', 'private-input'], 2, 'unexpected extra argument'],
  ])

  // Distinguish each unary minus from subtraction, even after a wide character.
  source('adjust.blasto', `function main(east: i8, west: i8, undo: boolean): void {
    const floor: i8 = -128;
    console.log("🍎 ", undo ? -(east - -west) : floor);
}`)
  checkCalculation('adjust', [
    [['-6', '2', 'true'], 0, '🍎 4'],
    [['-128', '-128', 'false'], 0, '🍎 -128'],
    [['-128', '0', 'true'], 1, 'negation overflow in main at line 3, column 30'],
    [['127', '1', 'true'], 1, 'subtraction overflow in main at line 3, column 37'],
    [['127', '-128', 'true'], 1, 'negation overflow in main at line 3, column 39'],
  ])

  // A sale and a delivery of six both move six apples. Only i64::MIN overflows.
  const minimum = '-9223372036854775808'
  const maximum = '9223372036854775807'
  source('private-stock.blasto', `export function moved(change: i64): i64 {
    return Math.abs(change);
}`.replaceAll('\n', '\r\n'))
  source('movement.blasto', `import { moved } from "./private-stock.blasto";
function main(change: i64): void {
    console.log(moved(change));
}`)
  checkCalculation('movement', [
    [['-6'], 0, '6'],
    [['6'], 0, '6'],
    [['0'], 0, '0'],
    [[maximum], 0, maximum],
    [['-' + maximum], 0, maximum],
    [[minimum], 1, 'absolute value overflow in moved at line 2, column 12'],
    [[], 2, 'expected argument change: i64'],
    [[''], 2, 'expected argument change: i64'],
    [['private-input'], 2, 'expected argument change: i64'],
    [['9223372036854775808'], 2, 'expected argument change: i64'],
    [['-9223372036854775809'], 2, 'expected argument change: i64'],
    [[minimum, 'private-input'], 2, 'unexpected extra argument'],
  ])

  // The inner call and both operators must succeed before the outer call runs.
  source('difference.blasto', `function main(east: i64, west: i64, shops: i64, show: boolean): void {
    console.log("🍎 ", show ? Math.abs(east - Math.abs(west / shops)) : 0);
}`)
  checkCalculation('difference', [
    [['1', '-6', '2', 'true'], 0, '🍎 2'],
    [[minimum, minimum, '0', 'false'], 0, '🍎 0'],
    [[minimum, '0', '1', 'true'], 1, 'absolute value overflow in main at line 2, column 30'],
    [[minimum, '1', '1', 'true'], 1, 'subtraction overflow in main at line 2, column 44'],
    [[minimum, minimum, '1', 'true'], 1, 'absolute value overflow in main at line 2, column 46'],
    [[minimum, minimum, '0', 'true'], 1, 'division by zero in main at line 2, column 60'],
    [[minimum, minimum, '-1', 'true'], 1, 'division overflow in main at line 2, column 60'],
  ])

  // The shelf can have no space left, but its limit cannot be negative.
  source('private-stock.blasto', `export function shelve(change: i64, limit: i64): i64 {
    return Math.clamp(change, 0, limit);
}`.replaceAll('\n', '\r\n'))
  source('shelf.blasto', `import { shelve } from "./private-stock.blasto";
function main(change: i64, limit: i64): void {
    console.log(shelve(change, limit));
}`)
  checkCalculation('shelf', [
    [['6', '4'], 0, '4'],
    [['2', '4'], 0, '2'],
    [['6', '0'], 0, '0'],
    [[minimum, maximum], 0, '0'],
    [[maximum, maximum], 0, maximum],
    [['6', '-1'], 1, 'Math.clamp limits reversed in shelve at line 2, column 12'],
    [['6', minimum], 1, 'Math.clamp limits reversed in shelve at line 2, column 12'],
    [['6'], 2, 'expected argument limit: i64'],
    [['6', ''], 2, 'expected argument limit: i64'],
    [['6', 'private-input'], 2, 'expected argument limit: i64'],
    [['6', '9223372036854775808'], 2, 'expected argument limit: i64'],
    [['6', '-1', 'private-input'], 2, 'unexpected extra argument'],
  ])

  // Report the first failure in the value, lower limit or upper limit before checking the range.
  source('limits.blasto', `function main(change: i64, shops: i64, limit: i64, low: i64, high: i64, show: boolean): void {
    console.log("🍎 ", show ? Math.clamp(Math.clamp(change / shops, 0, limit), Math.abs(low), high - 1) : 0);
}`)
  checkCalculation('limits', [
    [['6', '2', '4', '0', '5', 'true'], 0, '🍎 3'],
    [['6', '0', '-1', minimum, minimum, 'false'], 0, '🍎 0'],
    [['6', '0', '-1', minimum, minimum, 'true'], 1, 'division by zero in main at line 2, column 59'],
    [['6', '2', '-1', minimum, minimum, 'true'], 1, 'Math.clamp limits reversed in main at line 2, column 41'],
    [['6', '2', '4', minimum, minimum, 'true'], 1, 'absolute value overflow in main at line 2, column 79'],
    [['6', '2', '4', '0', minimum, 'true'], 1, 'subtraction overflow in main at line 2, column 99'],
    [['6', '2', '4', '0', '0', 'true'], 1, 'Math.clamp limits reversed in main at line 2, column 30'],
  ])

  // A label can hold up to 255 apples. Report the conversion in the imported helper.
  source('private-stock.blasto', `export function label(count: u16): u8 {
    return u8(count);
}`.replaceAll('\n', '\r\n'))
  source('label.blasto', `import { label } from "./private-stock.blasto";
function main(count: u16): void {
    console.log("Apples ", label(count));
}`)
  checkCalculation('label', [
    [['0'], 0, 'Apples 0'],
    [['255'], 0, 'Apples 255'],
    [['256'], 1, 'invalid decimal or integer out of range for u8 in label at line 2, column 12'],
    [['65535'], 1, 'invalid decimal or integer out of range for u8 in label at line 2, column 12'],
    [[], 2, 'expected argument count: u16'],
    [[''], 2, 'expected argument count: u16'],
    [['private-count'], 2, 'expected argument count: u16'],
    [['65536'], 2, 'expected argument count: u16'],
    [['256', 'private-extra'], 2, 'unexpected extra argument'],
  ])

  // The first failing call wins. Only the final conversion in a guard can choose else.
  source('labels.blasto', `function main(raw: string, shops: u16, show: boolean): void {
    const each = show ? u8(checked_u16(raw) / shops) : 0;
    if (const count = checked_u8(u16(raw))) { console.log("🍎 ", each, " ", count); } else { console.log("🍎 ", each, " Too many"); }
}`)
  checkCalculation('labels', [
    [['255', '1', 'true'], 0, '🍎 255 255'],
    [['256', '2', 'true'], 0, '🍎 128 Too many'],
    [['256', '0', 'false'], 0, '🍎 0 Too many'],
    [['private-count', '0', 'false'], 1, 'invalid decimal or integer out of range for u16 in main at line 3, column 34'],
    [['private-count', '0', 'true'], 1, 'invalid decimal or integer out of range for u16 in main at line 2, column 28'],
    [['256', '0', 'true'], 1, 'division by zero in main at line 2, column 45'],
    [['256', '1', 'true'], 1, 'invalid decimal or integer out of range for u8 in main at line 2, column 25'],
  ])

  // Splitting a change and then reversing it can overflow at either division.
  source('private-stock.blasto', `export function undoChange(change: i8, shops: i8): i8 {
    let each = change / shops;
    each /= -1;
    return each;
}`.replaceAll('\n', '\r\n'))
  source('stock.blasto', `import { undoChange } from "./private-stock.blasto";
function main(change: i8, shops: i8): void {
    console.log(undoChange(change, shops));
}`)
  checkCalculation('stock', [
    [['-6', '2'], 0, '3'],
    [['-127', '1'], 0, '127'],
    [['-128', '2'], 0, '64'],
    [['-128', '-1'], 1, 'division overflow in undoChange at line 2, column 23'],
    [['-128', '1'], 1, 'division overflow in undoChange at line 3, column 10'],
    [['-128', '0'], 1, 'division by zero in undoChange at line 2, column 23'],
    [['-128'], 2, 'expected argument shops: i8'],
    [['-128', 'private-input'], 2, 'expected argument shops: i8'],
  ])

  // A zero quotient fails at /=, but a zero divisor on the right fails at / first.
  source('shrinking.blasto', `function main(start: i8, a: i8, b: i8): void {
    let rounds = 0;
    for (let n = start; n > 1; n // /= 1
        /= a / b) { rounds++; }
    console.log(rounds);
}`)
  checkCalculation('shrinking', [
    [['8', '4', '2'], 0, '3'],
    [['1', '0', '0'], 0, '0'],
    [['8', '1', '2'], 1, 'division by zero in main at line 4, column 9'],
    [['8', '1', '0'], 1, 'division by zero in main at line 4, column 14'],
    [['8', '-128', '-1'], 1, 'division overflow in main at line 4, column 14'],
  ])

  // Fill large packs first, then small packs with the remaining apples.
  source('private-packs.blasto', `export function leftovers(apples: u32, large: u32, small: u32): u32 {
    return apples % large % small;
}`.replaceAll('\n', '\r\n'))
  source('packs.blasto', `import { leftovers } from "./private-packs.blasto";
function main(apples: u32, large: u32, small: u32): void {
    console.log(leftovers(apples, large, small));
}`)
  checkCalculation('packs', [
    [['25', '10', '4'], 0, '1'],
    [['17', '10', '4'], 0, '3'],
    [['0', '10', '4'], 0, '0'],
    [['25', '0', '4'], 1, 'remainder by zero in leftovers at line 2, column 19'],
    [['25', '10', '0'], 1, 'remainder by zero in leftovers at line 2, column 27'],
    [['25', '0', '0'], 1, 'remainder by zero in leftovers at line 2, column 19'],
    [['25', '0'], 2, 'expected argument small: u32'],
    [['25', '0', 'private-input'], 2, 'expected argument small: u32'],
  ])

  // Both pack sizes are checked where they update the number left.
  source('private-packs.blasto', `export function leftovers(apples: u32, large: u32, small: u32): u32 {
    let left = apples;
    left %= large;
    left %= small;
    return left;
}`.replaceAll('\n', '\r\n'))
  checkCalculation('packs', [
    [['25', '10', '4'], 0, '1'],
    [['17', '10', '4'], 0, '3'],
    [['0', '10', '4'], 0, '0'],
    [['25', '0', '4'], 1, 'remainder by zero in leftovers at line 3, column 10'],
    [['25', '10', '0'], 1, 'remainder by zero in leftovers at line 4, column 10'],
    [['25', '0', '0'], 1, 'remainder by zero in leftovers at line 3, column 10'],
    [['25', '0'], 2, 'expected argument small: u32'],
    [['25', '0', 'private-input'], 2, 'expected argument small: u32'],
  ])

  // Each shop records a signed change. Only its own remainder can overflow.
  source('private-stock.blasto', `export function looseChange(east: i8, west: i8, pack: i8): i16 {
    const first = east % pack;
    let second = west;
    second %= pack;
    return i16(first) + i16(second);
}`.replaceAll('\n', '\r\n'))
  source('loose.blasto', `import { looseChange } from "./private-stock.blasto";
function main(east: i8, west: i8, pack: i8): void {
    console.log(looseChange(east, west, pack));
}`)
  checkCalculation('loose', [
    [['7', '-5', '3'], 0, '-1'],
    [['126', '126', '127'], 0, '252'],
    [['-128', '-128', '3'], 0, '-4'],
    [['-127', '127', '-1'], 0, '0'],
    [['-128', '4', '-1'], 1, 'remainder overflow in looseChange at line 2, column 24'],
    [['4', '-128', '-1'], 1, 'remainder overflow in looseChange at line 4, column 12'],
    [['-128', '4', '0'], 1, 'remainder by zero in looseChange at line 2, column 24'],
    [['-128', '4'], 2, 'expected argument pack: i8'],
    [['-128', '4', ''], 2, 'expected argument pack: i8'],
    [['-128', '4', 'private-input'], 2, 'expected argument pack: i8'],
  ])

  // If a % b gives zero, %= fails. If b is zero, % fails first.
  source('remainders.blasto', `function main(start: i8, a: i8, b: i8): void {
    let rounds = 0;
    for (let n = start; n > 1 || n < -1; n // %= 1
        %= a % b) { rounds++; }
    console.log(rounds);
}`)
  checkCalculation('remainders', [
    [['8', '5', '3'], 0, '1'],
    [['1', '0', '0'], 0, '0'],
    [['8', '4', '2'], 1, 'remainder by zero in main at line 4, column 9'],
    [['8', '4', '0'], 1, 'remainder by zero in main at line 4, column 14'],
    [['1', '-128', '-1'], 0, '0'],
    [['-128', '-1', '2'], 1, 'remainder overflow in main at line 4, column 9'],
    [['-128', '-128', '-1'], 1, 'remainder overflow in main at line 4, column 14'],
  ])

  // Count the bags before the apples. A final zero cannot undo an earlier overflow.
  source('private-apples.blasto', `export function apples(crates: u8, perCrate: u8, perBag: u8): u8 {
    return crates * perCrate * perBag;
}`.replaceAll('\n', '\r\n'))
  source('orchard.blasto', `import { apples } from "./private-apples.blasto";
function main(crates: u8, perCrate: u8, perBag: u8): void {
    console.log(apples(crates, perCrate, perBag));
}`)
  checkCalculation('orchard', [
    [['2', '4', '3'], 0, '24'],
    [['5', '3', '17'], 0, '255'],
    [['0', '16', '16'], 0, '0'],
    [['16', '16', '1'], 1, 'multiplication overflow in apples at line 2, column 19'],
    [['8', '4', '8'], 1, 'multiplication overflow in apples at line 2, column 30'],
    [['16', '16', '0'], 1, 'multiplication overflow in apples at line 2, column 19'],
    [['16', '16'], 2, 'expected argument perBag: u8'],
    [['16', '16', 'private-input'], 2, 'expected argument perBag: u8'],
  ])

  // The running total can overflow at either update in the imported helper.
  source('private-apples.blasto', `export function apples(crates: u8, perCrate: u8, perBag: u8): u8 {
    let total = crates;
    total *= perCrate;
    total *= perBag;
    return total;
}`.replaceAll('\n', '\r\n'))
  checkCalculation('orchard', [
    [['2', '4', '3'], 0, '24'],
    [['5', '3', '17'], 0, '255'],
    [['0', '16', '16'], 0, '0'],
    [['16', '16', '0'], 1, 'multiplication overflow in apples at line 3, column 11'],
    [['8', '4', '8'], 1, 'multiplication overflow in apples at line 4, column 11'],
    [['16', '16'], 2, 'expected argument perBag: u8'],
    [['16', '16', 'private-input'], 2, 'expected argument perBag: u8'],
  ])

  // A loop update evaluates its right side before multiplying the counter.
  source('growing.blasto', `function main(start: i8, a: i8, b: i8): void {
    let rounds = 0;
    for (let n = start; n < 64; n // *= 1
        *= a * b) { rounds++; }
    console.log(rounds);
}`)
  checkCalculation('growing', [
    [['8', '4', '2'], 0, '1'],
    [['8', '4', '4'], 1, 'multiplication overflow in main at line 4, column 9'],
    [['8', '-128', '-1'], 1, 'multiplication overflow in main at line 4, column 14'],
  ])

  source('nested.blasto', `function main(a: i8, b: i8, c: i8): void {
    console.log(a * (b * c));
}`)
  checkCalculation('nested', [
    [['-8', '4', '4'], 0, '-128'],
    [['8', '4', '4'], 1, 'multiplication overflow in main at line 2, column 19'],
    [['0', '-128', '-1'], 1, 'multiplication overflow in main at line 2, column 24'],
  ])

  // A missing box points to the opening bracket in the imported helper.
  source('private-boxes.blasto', `export function pick(slot: u32): u32 {
    const boxes: u32[] = [12, 8];
    return boxes[slot];
}`.replaceAll('\n', '\r\n'))
  source('boxes.blasto', `import { pick } from "./private-boxes.blasto";
function main(slot: u32): void {
    console.log("Apples ", pick(slot));
}`)
  checkCalculation('boxes', [
    [['0'], 0, 'Apples 12'],
    [['1'], 0, 'Apples 8'],
    [['2'], 1, 'list index out of bounds in pick at line 3, column 17'],
    [['4294967295'], 1, 'list index out of bounds in pick at line 3, column 17'],
    [[], 2, 'expected argument slot: u32'],
    [[''], 2, 'expected argument slot: u32'],
    [['private-slot'], 2, 'expected argument slot: u32'],
    [['4294967296'], 2, 'expected argument slot: u32'],
    [['2', 'private-extra'], 2, 'unexpected extra argument'],
  ])

  // Each bracket has a distinct location. A guarded or defaulted read can be missing.
  source('order.blasto', `function main(slot: u32, strict: boolean): void {
    const boxes: u32[] = [0, 8];
    const order = [1, 2];
    if (strict) { console.log("🍎 ", boxes[order[slot - 1]]); return; }
    const count = boxes[slot] ?? 12;
    if (const item = boxes[slot]) { console.log(item, " ", count); } else { console.log("Missing ", count); }
}`)
  checkCalculation('order', [
    [['1', 'true'], 0, '🍎 8'],
    [['2', 'true'], 1, 'list index out of bounds in main at line 4, column 42'],
    [['3', 'true'], 1, 'list index out of bounds in main at line 4, column 48'],
    [['0', 'true'], 1, 'subtraction overflow in main at line 4, column 54'],
    [['0', 'false'], 0, '0 0'],
    [['1', 'false'], 0, '8 8'],
    [['2', 'false'], 0, 'Missing 12'],
  ])

  // A missing label fails at the bracket. A missing letter fails at charAt.
  source('private-labels.blasto', `export function letter(slot: u32, position: u32): string {
    const names: string[] = ["Apple", "Café"];
    return names[slot].charAt(position);
}`.replaceAll('\n', '\r\n'))
  source('letters.blasto', `import { letter } from "./private-labels.blasto";
function main(slot: u32, position: u32): void {
    console.log(letter(slot, position));
}`)
  checkCalculation('letters', [
    [['0', '4'], 0, 'e'],
    [['1', '3'], 0, 'é'],
    [['0', '5'], 1, 'string index out of bounds in letter at line 3, column 24'],
    [['1', '4294967295'], 1, 'string index out of bounds in letter at line 3, column 24'],
    [['2', '5'], 1, 'list index out of bounds in letter at line 3, column 17'],
    [['2'], 2, 'expected argument position: u32'],
    [['2', 'private-position'], 2, 'expected argument position: u32'],
  ])

  // The first failing read wins. A guard or fallback handles only its final read.
  source('initial.blasto', `function main(name: string, position: u32, next: u32, strict: boolean): void {
    if (strict) { console.log("🍎 ", name.charAt(position - 1).charAt(next)); return; }
    const fallback = name.charAt(position) ?? "?";
    if (const c = name.charAt(position)) { console.log(c, fallback); } else { console.log("Missing ", fallback); }
}`)
  checkCalculation('initial', [
    [['é🍵', '2', '0', 'true'], 0, '🍎 🍵'],
    [['é🍵', '3', '1', 'true'], 1, 'string index out of bounds in main at line 2, column 42'],
    [['private-label', '1', '1', 'true'], 1, 'string index out of bounds in main at line 2, column 63'],
    [['', '0', '1', 'true'], 1, 'subtraction overflow in main at line 2, column 58'],
    [['é🍵', '1', '0', 'false'], 0, '🍵🍵'],
    [['é🍵', '2', '0', 'false'], 0, 'Missing ?'],
    [['', '0', '0', 'false'], 0, 'Missing ?'],
  ])

  // A negative start or count points to the method in the imported helper.
  source('private-short.blasto', `export function shorten(name: string, start: i64, count: i64): string {
    return name.substr(start, count);
}`.replaceAll('\n', '\r\n'))
  source('short.blasto', `import { shorten } from "./private-short.blasto";
function main(name: string, start: i64, count: i64): void {
    console.log(shorten(name, start, count));
}`)
  checkCalculation('short', [
    [['Café', '2', '2'], 0, 'fé'],
    [['A🍵é', '1', maximum], 0, '🍵é'],
    [['A🍵é', maximum, '1'], 0, ''],
    [['Café', '2', '0'], 0, ''],
    [['private-label', '-1', '2'], 1, 'substr needs a nonnegative start and count in shorten at line 2, column 17'],
    [['Café', '2', '-1'], 1, 'substr needs a nonnegative start and count in shorten at line 2, column 17'],
    [['', maximum, minimum], 1, 'substr needs a nonnegative start and count in shorten at line 2, column 17'],
    [['Café', '-1'], 2, 'expected argument count: i64'],
    [['Café', 'private-start', '2'], 2, 'expected argument start: i64'],
    [['Café', '-1', '9223372036854775808'], 2, 'expected argument count: i64'],
    [['Café', '2', '-1', 'private-extra'], 2, 'unexpected extra argument'],
  ])

  // A receiver and its arguments run before each call. Only charAt can be missing.
  source('tag.blasto', `function main(name: string, slot: u32, start: i64, size: i64, count: i64, strict: boolean): void {
    if (strict) { console.log("🍎 ", name.charAt(slot).substr(start, 1 / size).substr(0, count)); return; }
    const c = name.substr(start, 1).charAt(0) ?? name.slice(-2, -1);
    if (const letter = name.substr(0, count).charAt(0)) { console.log(letter, c); } else { console.log("Missing ", c); }
}`)
  checkCalculation('tag', [
    [['Café', '3', '0', '1', '1', 'true'], 0, '🍎 é'],
    [['Café', '4', '-1', '0', '-1', 'true'], 1, 'string index out of bounds in main at line 2, column 42'],
    [['Café', '3', '-1', '0', '-1', 'true'], 1, 'division by zero in main at line 2, column 71'],
    [['Café', '3', '-1', '1', '-1', 'true'], 1, 'substr needs a nonnegative start and count in main at line 2, column 55'],
    [['Café', '3', '0', '1', '-1', 'true'], 1, 'substr needs a nonnegative start and count in main at line 2, column 79'],
    [['Café', '4', '3', '0', '1', 'false'], 0, 'Cé'],
    [['Café', '4', '4', '0', '0', 'false'], 0, 'Missing f'],
    [['Café', '4', '-1', '0', '0', 'false'], 1, 'substr needs a nonnegative start and count in main at line 3, column 20'],
    [['Café', '4', '4', '0', '-1', 'false'], 1, 'substr needs a nonnegative start and count in main at line 4, column 29'],
  ])

  // The apple takes four bytes but only one column in the imported helper.
  source('private-label.blasto', `export function label(boxes: i64): string {
    return "🍎".repeat(boxes);
}`.replaceAll('\n', '\r\n'))
  source('stickers.blasto', `import { label } from "./private-label.blasto";
function main(boxes: i64): void {
    console.log(label(boxes));
}`)
  checkCalculation('stickers', [
    [['2'], 0, '🍎🍎'],
    [['0'], 0, ''],
    [['-1'], 1, 'repeat needs a nonnegative count in label at line 2, column 16'],
    [[minimum], 1, 'repeat needs a nonnegative count in label at line 2, column 16'],
    [[], 2, 'expected argument boxes: i64'],
    [['private-count'], 2, 'expected argument boxes: i64'],
    [['9223372036854775808'], 2, 'expected argument boxes: i64'],
    [['-1', 'private-extra'], 2, 'unexpected extra argument'],
  ])

  // Evaluate the label and count before repeat, even when the label is empty.
  source('copies.blasto', `function main(name: string, size: i64, pack: i64, copies: i64): void {
    console.log(name.substr(0, size).repeat(2 / pack).repeat(copies));
}`)
  checkCalculation('copies', [
    [['Café', '4', '2', '2'], 0, 'CaféCafé'],
    [['', '0', '1', maximum], 0, ''],
    [['private-label', '-1', '0', '-1'], 1, 'substr needs a nonnegative start and count in main at line 2, column 22'],
    [['private-label', '1', '0', '-1'], 1, 'division by zero in main at line 2, column 47'],
    [['private-label', '1', '-1', '-1'], 1, 'repeat needs a nonnegative count in main at line 2, column 38'],
    [['', '0', '1', '-1'], 1, 'repeat needs a nonnegative count in main at line 2, column 55'],
  ])

  source('private-names.blasto', `export function countNames(separator: string): u32 {
    return "Apple,Pear".split(separator).length;
}`.replaceAll('\n', '\r\n'))
  source('names.blasto', `import { countNames } from "./private-names.blasto";
function main(separator: string): void {
    console.log(countNames(separator));
}`)
  checkCalculation('names', [
    [[','], 0, '2'],
    [[';'], 0, '1'],
    [[''], 1, 'split needs a nonempty separator in countNames at line 2, column 25'],
    [[], 2, 'expected argument separator: string'],
    [['', 'private-extra'], 2, 'unexpected extra argument'],
  ])

  // Only the last split takes the fallback. The row and separator are checked first.
  source('rows.blasto', `function main(saved: string, between: string, next: string, slot: u32, size: i64, guard: boolean): void {
    if (guard) {
        if (const names: string[] = saved.split(between)[slot].split(next)) {
            console.log(names.length);
        } else { console.log("Check the list"); }
        return;
    }
    console.log("🍎 ", saved.split(between)[slot].split(next.substr(0, size)).length);
}`)
  checkCalculation('rows', [
    [['Apple;Pear🍵Plum🍵', ';', '🍵', '1', '1', 'false'], 0, '🍎 3'],
    [['private-row', '', '', '1', '-1', 'false'], 1, 'split needs a nonempty separator in main at line 8, column 29'],
    [['private-row', ';', '', '1', '-1', 'false'], 1, 'list index out of bounds in main at line 8, column 43'],
    [['private-row', ';', '', '0', '-1', 'false'], 1, 'substr needs a nonnegative start and count in main at line 8, column 61'],
    [['private-row', ';', 'private-separator', '0', '0', 'false'], 1, 'split needs a nonempty separator in main at line 8, column 50'],
    [[','.repeat(1023), ';', ',', '0', '1', 'false'], 0, '🍎 1024'],
    [[','.repeat(1024), ';', ',', '0', '1', 'false'], 1, 'list limit exceeded (1024 items) in main at line 8, column 50'],
    [['private-row' + ';'.repeat(1024), ';', '', '0', '-1', 'false'], 1, 'list limit exceeded (1024 items) in main at line 8, column 29'],
    [['private-row', '', '', '0', '0', 'true'], 1, 'split needs a nonempty separator in main at line 3, column 43'],
    [['private-row' + ';'.repeat(1024), ';', '', '0', '0', 'true'], 1, 'list limit exceeded (1024 items) in main at line 3, column 43'],
    [['private-row', ';', '', '0', '0', 'true'], 0, 'Check the list'],
    [[','.repeat(1023), ';', ',', '0', '1', 'true'], 0, '1024'],
    [[','.repeat(1024), ';', ',', '0', '1', 'true'], 0, 'Check the list'],
  ])

  // A full list fails at push in the imported helper. A longer input fails at split.
  source('private-fruit.blasto', `export function addPlum(saved: string): u32 {
    let names: string[] = saved.split(",");
    names.push("Plum");
    return names.length;
}`.replaceAll('\n', '\r\n'))
  source('fruit.blasto', `import { addPlum } from "./private-fruit.blasto";
function main(saved: string): void {
    console.log(addPlum(saved));
}`)
  checkCalculation('fruit', [
    [['Apple,Pear'], 0, '3'],
    [['Pear,'.repeat(1022) + 'Apple'], 0, '1024'],
    [['Pear,'.repeat(1023) + 'private-apple'], 1, 'list limit exceeded (1024 items) in addPlum at line 3, column 11'],
    [['Pear,'.repeat(1024) + 'private-apple'], 1, 'list limit exceeded (1024 items) in addPlum at line 2, column 33'],
    [[], 2, 'expected argument saved: string'],
  ])

  // Each push has its own location. Even a guarded update must evaluate its argument.
  source('append.blasto', `function main(saved: string, copies: i64, guard: boolean): void {
    let names: string[] = saved.split(",");
    if (guard) {
        if (names.tryPush("é".repeat(copies))) { console.log(names.length); }
        else { console.log("Full ", names.length, " ", names[0]); }
        return;
    }
    names.push("🍎"); names.push("é".repeat(copies));
    console.log(names.length);
}`)
  checkCalculation('append', [
    [[','.repeat(1021), '0', 'false'], 0, '1024'],
    [[','.repeat(1022), '0', 'false'], 1, 'list limit exceeded (1024 items) in main at line 8, column 28'],
    [[','.repeat(1023), '-1', 'false'], 1, 'list limit exceeded (1024 items) in main at line 8, column 11'],
    [[','.repeat(1022), '-1', 'false'], 1, 'repeat needs a nonnegative count in main at line 8, column 37'],
    [['', '524286', 'false'], 0, '3'],
    [['', '524287', 'false'], 1, 'list text limit exceeded (1 MiB) in main at line 8, column 28'],
    [['Plum', '524286', 'true'], 0, '2'],
    [['Plum', '524287', 'true'], 0, 'Full 1 Plum'],
    [['Plum' + ','.repeat(1023), '0', 'true'], 0, 'Full 1024 Plum'],
    [[','.repeat(1023), '-1', 'true'], 1, 'repeat needs a nonnegative count in main at line 4, column 31'],
    [[',', 'private-count', 'true'], 2, 'expected argument copies: i64'],
  ])

  // The missing slot belongs to the set call in the imported helper.
  source('private-replace.blasto', `export function replaceFruit(slot: u32): string {
    let names: string[] = ["Apple", "Pear"];
    names.set(slot, "Plum");
    return names.join(", ");
}`.replaceAll('\n', '\r\n'))
  source('replace.blasto', `import { replaceFruit } from "./private-replace.blasto";
function main(slot: u32): void {
    console.log(replaceFruit(slot));
}`)
  checkCalculation('replace', [
    [['0'], 0, 'Plum, Pear'],
    [['1'], 0, 'Apple, Plum'],
    [['2'], 1, 'list index out of bounds in replaceFruit at line 3, column 11'],
    [['4294967295'], 1, 'list index out of bounds in replaceFruit at line 3, column 11'],
    [[], 2, 'expected argument slot: u32'],
    [['private-slot'], 2, 'expected argument slot: u32'],
  ])

  // Evaluate the position and value before checking the replacement, even with trySet.
  source('change.blasto', `function main(saved: string, slot: u32, copies: i64, guard: boolean): void {
    let names: string[] = JSON.parse(saved);
    if (guard) {
        if (names.trySet(slot - 1, "é".repeat(copies))) { console.log(names.length); }
        else { console.log(names.join(", ")); }
        return;
    }
    names.set(0, "🍎"); names.set(slot - 1, "é".repeat(copies));
    console.log(names.length);
}`)
  const fruits = '["Plum","Pear"]'
  checkCalculation('change', [
    [['[]', '0', '-1', 'false'], 1, 'list index out of bounds in main at line 8, column 11'],
    [[fruits, '0', '-1', 'false'], 1, 'subtraction overflow in main at line 8, column 39'],
    [[fruits, '3', '-1', 'false'], 1, 'repeat needs a nonnegative count in main at line 8, column 48'],
    [[fruits, '3', '524287', 'false'], 1, 'list index out of bounds in main at line 8, column 30'],
    [[fruits, '2', '524286', 'false'], 0, '2'],
    [[fruits, '2', '524287', 'false'], 1, 'list text limit exceeded (1 MiB) in main at line 8, column 30'],
    [[fruits, '2', '524286', 'true'], 0, '2'],
    [[fruits, '2', '524287', 'true'], 0, 'Plum, Pear'],
    [[fruits, '3', '1', 'true'], 0, 'Plum, Pear'],
    [[fruits, '0', '-1', 'true'], 1, 'subtraction overflow in main at line 4, column 31'],
    [[fruits, '3', '-1', 'true'], 1, 'repeat needs a nonnegative count in main at line 4, column 40'],
  ])

  // A bracket may be on a different line from the list name.
  source('private-rename.blasto', `export function renameFruit(slot: u32): string {
    let names: string[] = ["Apple", "Pear"];
    names
        [slot] = "Plum";
    return names.join(", ");
}`.replaceAll('\n', '\r\n'))
  source('rename.blasto', `import { renameFruit } from "./private-rename.blasto";
function main(slot: u32): void {
    console.log(renameFruit(slot));
}`)
  checkCalculation('rename', [
    [['0'], 0, 'Plum, Pear'],
    [['1'], 0, 'Apple, Plum'],
    [['2'], 1, 'list index out of bounds in renameFruit at line 4, column 9'],
    [['4294967295'], 1, 'list index out of bounds in renameFruit at line 4, column 9'],
    [[], 2, 'expected argument slot: u32'],
    [['private-slot'], 2, 'expected argument slot: u32'],
  ])

  // Both writes and the read have distinct locations. Check the index and value first.
  source('rewrite.blasto', `function main(saved: string, slot: u32, copies: i64): void {
    let names: string[] = JSON.parse(saved);
    names[0] = "🍎"; names [slot - 1] = names[1].repeat(copies);
    console.log(names.length);
}`)
  const pair = '["Plum","é"]'
  checkCalculation('rewrite', [
    [['[]', '0', '-1'], 1, 'list index out of bounds in main at line 3, column 10'],
    [[pair, '0', '-1'], 1, 'subtraction overflow in main at line 3, column 33'],
    [['["Plum"]', '3', '-1'], 1, 'list index out of bounds in main at line 3, column 45'],
    [[pair, '3', '-1'], 1, 'repeat needs a nonnegative count in main at line 3, column 49'],
    [[pair, '3', '524287'], 1, 'list index out of bounds in main at line 3, column 27'],
    [[pair, '2', '524286'], 0, '2'],
    [[pair, '2', '524287'], 1, 'list text limit exceeded (1 MiB) in main at line 3, column 27'],
  ])

  // Report the remove call in the imported helper.
  source('private-remove.blasto', `export function removeFruit(slot: u32): string {
    let names: string[] = ["Apple", "Pear"];
    names.remove(slot);
    return names.join(", ");
}`.replaceAll('\n', '\r\n'))
  source('remove-fruit.blasto', `import { removeFruit } from "./private-remove.blasto";
function main(slot: u32): void {
    console.log(removeFruit(slot));
}`)
  checkCalculation('remove-fruit', [
    [['0'], 0, 'Pear'],
    [['1'], 0, 'Apple'],
    [['2'], 1, 'list index out of bounds in removeFruit at line 3, column 11'],
    [['4294967295'], 1, 'list index out of bounds in removeFruit at line 3, column 11'],
    [[], 2, 'expected argument slot: u32'],
    [['private-slot'], 2, 'expected argument slot: u32'],
  ])

  // The second removal sees a shorter list. Both forms calculate the slot first.
  source('shorten.blasto', `function main(saved: string, slot: u32, guard: boolean): void {
    let names: string[] = JSON.parse(saved);
    if (guard) {
        if (names.tryRemove(slot - 1)) { console.log(names.join(", ")); }
        else { console.log("Kept ", names.join(", ")); }
        return;
    }
    names.remove(0); names.remove(slot - 1);
    console.log(names.length);
}`)
  checkCalculation('shorten', [
    [['[]', '0', 'false'], 1, 'list index out of bounds in main at line 8, column 11'],
    [[fruits, '0', 'false'], 1, 'subtraction overflow in main at line 8, column 40'],
    [[fruits, '1', 'false'], 0, '0'],
    [[fruits, '2', 'false'], 1, 'list index out of bounds in main at line 8, column 28'],
    [[fruits, '0', 'true'], 1, 'subtraction overflow in main at line 4, column 34'],
    [[fruits, '1', 'true'], 0, 'Pear'],
    [[fruits, '3', 'true'], 0, 'Kept Plum, Pear'],
  ])

  // The two-byte separator counts toward the result, even when the names fit.
  source('private-fruit-label.blasto', `export function fruitLabel(names: string[]): string {
    return names.join(", ");
}`.replaceAll('\n', '\r\n'))
  source('fruit-label.blasto', `import { fruitLabel } from "./private-fruit-label.blasto";
function main(count: i64, last: string): void {
    console.log(fruitLabel(["é".repeat(count), last]).bytes());
}`)
  checkCalculation('fruit-label', [
    [['0', 'Pear'], 0, '6'],
    [['524286', 'é'], 0, '1048576'],
    [['524286', 'é!'], 1, 'text result exceeds 1 MiB in fruitLabel at line 2, column 18'],
    [['524289', 'private-name'], 1, 'text result exceeds 1 MiB in main at line 3, column 33'],
    [['1'], 2, 'expected argument last: string'],
    [['private-count', 'Pear'], 2, 'expected argument count: i64'],
  ])

  // Both joins have their own location. Evaluate the list before its separator.
  source('separator.blasto', `function main(saved: string, divider: string, copies: i64, tail: string): void {
    console.log(saved.split(divider).join(["🍎".repeat(copies), tail].join()).bytes());
}`)
  checkCalculation('separator', [
    [['Apple|Pear', '|', '0', ' '], 0, '11'],
    [['A|B', '|', '262143', 'x'], 0, '1048576'],
    [['A|B', '|', '262143', 'xx'], 1, 'text result exceeds 1 MiB in main at line 2, column 38'],
    [['A', '|', '262143', 'xxx'], 0, '1'],
    [['A', '|', '262144', ''], 1, 'text result exceeds 1 MiB in main at line 2, column 70'],
    [['A', '|', '262145', ''], 1, 'text result exceeds 1 MiB in main at line 2, column 48'],
    [['A', '|', '-1', ''], 1, 'repeat needs a nonnegative count in main at line 2, column 48'],
    [['private-list', '', '-1', ''], 1, 'split needs a nonempty separator in main at line 2, column 23'],
  ])

  // Each divider grows by one byte. Count the unchanged text too.
  source('private-fruit-list.blasto', `export function fruitList(saved: string): string {
    return saved.replaceAll("|", ", ");
}`.replaceAll('\n', '\r\n'))
  source('fruit-list.blasto', `import { fruitList } from "./private-fruit-list.blasto";
function main(count: i64, tail: string): void {
    console.log(fruitList("|".repeat(count) + tail).bytes());
}`)
  checkCalculation('fruit-list', [
    [['0', 'Apple|Pear|Plum'], 0, '17'],
    [['524288', ''], 0, '1048576'],
    [['524288', 'x'], 1, 'text result exceeds 1 MiB in fruitList at line 2, column 18'],
    [['1048577', 'private-name'], 1, 'text result exceeds 1 MiB in main at line 3, column 31'],
    [['1'], 2, 'expected argument tail: string'],
    [['private-count', 'Pear'], 2, 'expected argument count: i64'],
  ])

  // Check each result separately, after the receiver, search and replacement.
  source('replacements.blasto', `function main(copies: i64, search: i64, size: i64, tail: string): void {
    console.log("a".repeat(copies).replaceAll("a".repeat(search), "é".repeat(size)).replaceAll("é", tail).bytes());
}`)
  checkCalculation('replacements', [
    [['5', '2', '1', '🍎'], 0, '9'],
    [['5', '0', '1', '🍎'], 0, '5'],
    [['524288', '1', '1', 'é'], 0, '1048576'],
    [['524289', '1', '1', ''], 1, 'text result exceeds 1 MiB in main at line 2, column 36'],
    [['262145', '1', '1', '🍎'], 1, 'text result exceeds 1 MiB in main at line 2, column 85'],
    [['1', '0', '524289', ''], 1, 'text result exceeds 1 MiB in main at line 2, column 71'],
    [['1', '-1', '-1', ''], 1, 'repeat needs a nonnegative count in main at line 2, column 51'],
    [['-1', '-1', '-1', ''], 1, 'repeat needs a nonnegative count in main at line 2, column 21'],
  ])

  // A missing item can take a fallback. A checked subtraction fails first.
  source('private-shelf.blasto', `export function last(names: string[]): string {
    return names[names.length // - 10
        - 1] ?? "Empty";
}`.replaceAll('\n', '\r\n'))
  source('basket.blasto', `import { last } from "./private-shelf.blasto";
function main(n: u32, saved: string): void {
    const names: string[] = JSON.parse(saved);
    if (n === 8) { console.log(last(names)); return; }
    if (n === 7) { console.log(names[0], n - 8); return; }
    if (n === 6) { console.log(n / (n - 6)); return; }
    if (n > 8) {
        const mixed = n${' - 1 * 1 + 1'.repeat(85)};
        console.log("mixed ", mixed, " then ", n${' - 1'.repeat(255)});
        return;
    }
    if (n === 5) { console.log("x".repeat(1048576) + "!"); return; }
    if (n === 4) { let count = n; count += 4294967295; return; }
    console.log("🍵 - ", n - 1 - 1);
}`)
  const basket = join(cwd, process.platform === 'win32' ? 'basket.exe' : 'basket')
  run(['build', 'basket.blasto', '--release', '-o', basket])
  run(['build', 'basket.blasto', '--release', '--target', 'wasm32-wasip1', '-o', 'basket.wasm'])
  for (const [command, ...prefix] of [[basket], [process.execPath, '--no-warnings', wasi, 'basket.wasm']]) {
    function checkBasket(n, saved, output, failure) {
      const result = spawnSync(command, [...prefix, String(n), saved], { cwd, encoding: 'utf8', timeout: 10000 })
      assert.ifError(result.error)
      assert.equal(result.stdout.replaceAll('\r\n', '\n'), output)
      assert.doesNotMatch(result.stderr, /private-shelf|private-input|basket\.blasto/)
      if (!failure) {
        assert.equal(result.status, 0, result.stderr)
        assert.equal(result.stderr, '')
      } else {
        assert.ok(result.status > 0, result.stderr)
        if (typeof failure === 'string') {
          // A WASI host can append its own stack trace after a trap.
          assert.equal(result.stderr.split(/\r?\n/)[0], failure)
          assert.doesNotMatch(result.stderr, /input\.rs/)
        } else {
          assert.match(result.stderr, failure)
          assert.doesNotMatch(result.stderr, /(?:addition|subtraction) overflow/)
        }
      }
    }
    checkBasket(8, '["Milk","Tea"]', 'Tea\n')
    checkBasket(8, '[]', '', 'subtraction overflow in last at line 3, column 9')
    checkBasket(8, '["private-input",1]', '', /invalid JSON list/)
    checkBasket(7, '[]', '', 'list index out of bounds in main at line 5, column 37')
    checkBasket(6, '[]', '', 'division by zero in main at line 6, column 34')
    checkBasket(5, '[]', '', 'text result exceeds 1 MiB in main at line 12, column 52')
    checkBasket(4, '[]', '', 'addition overflow in main at line 13, column 41')
    checkBasket(0, '["private-input"]', '', 'subtraction overflow in main at line 14, column 27')
    checkBasket(1, '[]', '', 'subtraction overflow in main at line 14, column 31')
    checkBasket(2, '[]', '🍵 - 0\n')
    // Both expressions in this branch have the maximum 256 terms.
    checkBasket(255, '[]', 'mixed 255 then 0\n')
    checkBasket(254, '[]', '', 'subtraction overflow in main at line 9, column 1066')
  }

  // Moving an operator must preserve the slice hint without attributing
  // a type error inside a helper call to the surrounding position.
  for (const [position, column, hint] of [
    ['n - 1', 30, 'slice-positions'],
    ['n * 2', 30, 'slice-positions'],
    ['n / 2', 30, 'slice-positions'],
    ['n % 2', 30, 'slice-positions'],
    ['i64(n)', 30, 'slice-positions'],
    ['i64(read(n))', 39, 'type-mismatch'],
    ['i64([1][0])', 30, 'slice-positions'],
    ['[1][n]', 34, 'type-mismatch'],
    ['Math.abs(n)', 30, 'slice-positions'],
    ['Math.abs(read(n))', 44, 'type-mismatch'],
    ['Math.clamp(n, 0, 2)', 30, 'slice-positions'],
    ['Math.clamp(1, 0, read(n))', 52, 'type-mismatch'],
    ['"é".substr(n, 1)', 30, 'slice-positions'],
    ['"é".substr(1, read(n))', 49, 'type-mismatch'],
    ['"é".repeat(n)', 30, 'slice-positions'],
    ['"é".repeat(read(n))', 46, 'type-mismatch'],
    ['((n - 1) - 1)', 30, 'slice-positions'],
    ['read(n - 1)', 35, 'type-mismatch'],
    ['read(n + 1)', 35, 'type-mismatch'],
    ['read(n * 2)', 35, 'type-mismatch'],
    ['read(n / 2)', 35, 'type-mismatch'],
    ['read(n % 2)', 35, 'type-mismatch'],
  ]) {
    source('position.blasto', `function read(amount: u32): u32 { return amount; }
function main(n: i64): void {
    const names = ["Tea"];
    const part = names.slice(${position}, 2);
}`)
    const result = JSON.parse(run(['check', 'position.blasto', '--json'], false))
    assert.equal(result.code, 'compile')
    assert.equal(result.line, 4)
    assert.equal(result.column, column)
    assert.ok(result.docs.endsWith('#' + hint), result.message)
  }

  const sample = 'helpers.blasto'
  source(sample, `interface Product { name: string; price: u32; }
function show(input: string, separator: string): string {
    let result = "";
    if (let items: string[] = input.split(separator)) {
        const first = label(items);
        items.push("done");
        result = [first, " ", label(items)].join("");
    } else {
        result = "Invalid list";
    }
    return result;
}

function label(names: string[]): string { return names.join(""); }

function price(items: Product[]): u32 {
    let sum = 0;
    for (const item of items) { sum = sum + item.price; }
    return sum;
}

function cart(saved: string): u32 {
    let items: Product[] = JSON.parse(saved);
    const before = price(items);
    items.push({ name: "Soup", price: 3 });
    return price(items) - before;
}

function labels(): string {
    let names: string[] = "a🍵b🍵".split("🍵");
    return JSON.stringify(names);
}

function selected(flags: boolean[]): boolean { return flags[0]; }
function count(numbers: u8[]): u32 { return numbers.length; }
function forward(numbers: u8[]): u32 { return count(numbers); }

test(selected([true, false]) === true);
test(forward([1, 2]) === 2);
test(cart("[]") === 3);
test(cart(\`[{"name":"Tea","price":4}]\`) === 3);
test(labels() === \`["a","b",""]\`);
test(show("a,b", ",") === "ab abdone");
test(show("a", "") === "Invalid list");
test(show(",".repeat(1024), ",") === "Invalid list");
test("é🍵".charAt(1) === "🍵");
test("é🍵".charAt(2) ?? "?" === "?");
test("é🍵".chars() === 2);
test("é🍵".bytes() === 6);
test("aé🍵".substr(1, 2) === "é🍵");
test("é".substr(9223372036854775807, 1) === "");
test("é".substr(0, 9223372036854775807) === "é");
test("aaaaa".replaceAll("aa", "x") === "xxa");
test("🍵".replaceAll("", "-") === "🍵");
test("".repeat(9223372036854775807) === "");
test("é".repeat(524288).chars() === 524288);
test("a".repeat(524288).replaceAll("a", "é").bytes() === 1048576);
test(Math.clamp(-8, 0, 10) === 0);
test(Math.clamp(2, 0, 10) === 2);
test(Math.clamp(12, 0, 10) === 10);
test(u8(255).toString() === "255");
test(u16(65535).toString() === "65535");
test(u32(4294967295).toString() === "4294967295");
test(u64(18446744073709551615).toString() === "18446744073709551615");
test(i8(-128).toString() === "-128");
test(i16(-32768).toString() === "-32768");
test(i32(-2147483648).toString() === "-2147483648");
test(i64(-9223372036854775808).toString() === "-9223372036854775808");
test(true.toString() === "true");
test(false.toString() === "false");
test("🍵 01".toString() === "🍵 01");
test([2, 5].map(n => n.toString()).join(", ") === "2, 5");
function digit(n: u32): string {
    if (const c = u32(n).toString().charAt(1)) {
        return c;
    } else { return "Missing"; }
}
test(digit(12) === "2");
test(digit(9) === "Missing");

function main(): void {}`)

  // Each search reserves the whole array but stops evaluating the predicate early.
  const searches = `function budget(turns: u32): boolean {
    for (let i = 0; i < turns; i++) {}
    const items = [1, 2];
    const any = items.some(n => n === 1);
    const all = items.every(n => n === 2);
    const first = items.find(n => n === 1) ?? 0;
    return any && !all && first === 1;
}`
  source('predicates.blasto', `interface Product { name: string; price: u32; }
${searches}
function firstChoice(max: u32): string {
    const menu: Product[] = [{ name: "Tea", price: 4 }, { name: "Milk", price: 2 }];
    if (const found = menu.find((item: Product) => { return item.price <= max; })) {
        // A found record stays usable after removal.
        menu.remove(0);
        return found.name;
    } else {
        return "Sold out";
    }
}
function label(names: string[], prefix: string): string {
    if (const match = names.map(s => s.trim()).find(s => s.startsWith(prefix))) {
        return match;
    } else {
        return "Unknown";
    }
}
function emptyList(): boolean {
    const empty: u32[] = [];
    const any = empty.some(n => n > 0);
    const all = empty.every(n => n > 0);
    const first = empty.find(n => n > 0) ?? 7;
    return !any && all && first === 7;
}
test(firstChoice(4) === "Tea");
test(firstChoice(2) === "Milk");
test(firstChoice(1) === "Sold out");
test(label([" Lee ", " Zoë "], "Z") === "Zoë");
test(emptyList() === true);
test([1, 2, 3].filter(n => n > 1).every(n => n >= 2) === true);
test([1, 2].some(n => n > 2) === false);
test([1, 2].map(n => n * 2).find(n => n > 4) ?? 1 + 2 === 3);
test([false, true].find(flag => !flag) ?? true === false);
test([0, 1].find(n => n === 0) ?? [9][8] === 0);
test([2, 0].some(n => 6 / n === 3) === true);
test([2, 0].every(n => 6 / n === 1) === false);
test([2, 0].find(n => 6 / n === 3) ?? 0 === 2);
test(budget(999994) === true);
function main(): void {}`)

  // A slice owns a bounded copy. Its two positions are u32 even though
  // the existing string method with the same name uses signed i64 offsets.
  source('slices.blasto', `function preview(values: string[]): string {
    return values.slice(0, 2).join(", ");
}
function edit(): string {
    let names = ["Tea", "Milk", "Bread"];
    const saved = names.slice(1, names.length);
    names.remove(1);
    let copy = saved.slice(0, 1);
    copy.push("Eggs");
    return preview(saved) + " / " + preview(names) + " / " + preview(copy);
}
function choose(flag: boolean): string {
    const one = ["Tea"];
    const two = ["Milk", "Bread"];
    return preview(flag ? one : two);
}
function chooseSlice(flag: boolean): string {
    const names = ["Milk", "Tea"];
    return preview(flag ? names.slice(1, 2) : names);
}
function chooseTemporary(flag: boolean): string {
    const items = ["Milk", "Bread"];
    const picked = flag ? items.slice(0, 1) : ["Tea"];
    const reverse = flag ? ["Tea"] : items.slice(1, 2);
    const upper = flag ? items.map(n => n.toUpperCase()) : items.slice(0, 1);
    const lower = flag ? items.slice(1, 2) : (items.map(n => n.toLowerCase()));
    return picked.join(",") + "/" + reverse.join(",") + "/" + upper.join(",") + "/" + lower.join(",");
}
function exactBudget(flag: boolean): u32 {
    const items = ["Milk", "Tea"];
    for (let i = 0; i < 999998; i++) {}
    const picked = flag ? items.slice(0, 2) : items.map(n => n.trim());
    return picked.length;
}
// The full fixed list exceeds the text limit for a new growable copy.
// Reading its length must neither clone it nor spend any loop iterations.
function selectedSize(short: boolean): u32 {
    const items = ["x".repeat(1048576), "y"];
    const selected = short ? items.slice(0, 1) : items;
    return selected.length;
}
function count(turns: u32): u32 {
    for (let i = 0; i < turns; i++) {}
    const numbers: u32[] = [1, 2, 3];
    return numbers.slice(1, 4).length;
}
function menu.slice(n: u32): u32 { return n; }
function names(): string {
    const size = menu.slice(2);
    const menu = [" Tea ", "Milk", "Pie"];
    const first: string[] = menu.map(n => n.trim()).slice(0, size);
    let label = "";
    for (const name of first.slice(0, size)) { label += name; }
    return label;
}
test(edit() === "Milk, Bread / Tea, Bread / Milk, Eggs");
test(choose(true) === "Tea");
test(choose(false) === "Milk, Bread");
test(chooseSlice(true) === "Tea");
test(chooseSlice(false) === "Milk, Tea");
test(chooseTemporary(true) === "Milk/Tea/MILK,BREAD/Bread");
test(chooseTemporary(false) === "Tea/Bread/Milk/milk,bread");
test(exactBudget(true) === 2);
test(exactBudget(false) === 2);
test((true ? ["x".repeat(1048576), "y"] : ["Tea"].slice(0, 1)).length === 2);
test(selectedSize(false) === 2);
test(selectedSize(true) === 1);
test([1, 2, 3].slice(0, 2) === [1, 2]);
test(names() === "TeaMilk");
test(preview((["A", "B", "C"].slice(1, 4294967295))) === "B, C");
test([1, 2].slice(4294967295, 1).length === 0);
test([1, 2].slice(1, 1).length === 0);
test([1, 2].slice(1, 0).length === 0);
test([1, 0, 2].slice(1, 2)[0] ?? [3][4] === 0);
test([1, 2].slice(1, 2)[1] ?? 7 === 7);
test([1, 2].slice(0, 2).slice(1, 2).find(n => n > 0) ?? 0 === 2);
test(JSON.stringify([true, false].slice(1, 2)) === "[false]");
test("A🍵é".slice(-2, -1) === "🍵");
test("A🍵é".slice(-2, 3).slice(1, 2) === "é");
test("A🍵é".substr(1, 2) === "🍵é");
test(count(999998) === 2);
function main(): void {}`)

  // Signed positions must not wrap to a real index on 32-bit Wasm.
  source('at.blasto', `interface Item { name: string; }
function read(names: string[], position: i64): string {
    return names.at(position) ?? "Empty";
}
function saved(text: string): string {
    if (const items: Item[] = JSON.parse(text)) {
        if (const item = items.at(-1)) {
            return item.name;
        } else { return "Empty"; }
    } else { return "Invalid"; }
}
function choose(): string {
    const menu: string[] = [];
    if (const item = menu.at(0)) { return item; } else { menu.push("Tea"); }
    const last = menu.at(-1) ?? "Missing";
    menu.set(0, "Bread");
    const original: Item = { name: last };
    return menu.at(original) + "/" + (menu.at(0) ?? "");
}
function menu.at(item: Item): string { return item.name; }
test(choose() === "Tea/Bread");
test(read(["Milk", "Tea"], 0) === "Milk");
test(read(["Milk", "Tea"], 1) === "Tea");
test(read(["Milk", "Tea"], -2) === "Milk");
test(read(["Milk", "Tea"], -3) === "Empty");
test(read(["Milk", "Tea"], 2) === "Empty");
test(read(["Milk", "Tea"], -9223372036854775808) === "Empty");
test(read(["Milk", "Tea"], 9223372036854775807) === "Empty");
test(read(["Milk", "Tea"], 4294967296) === "Empty");
test(read(["Milk", "Tea"], -4294967297) === "Empty");
test(saved('[]') === "Empty");
test(saved('[{"name":"Milk"},{"name":"Tea"}]') === "Tea");
test(saved('[{},{"name":"Tea"}]') === "Invalid");
test([1, 0].at(-1) ?? [5][2] === 0);
test([true, false].at(-1) ?? true === false);
test([""].at(0) ?? "Missing" === "");
test([u64(18446744073709551615)].at(-1) ?? 0 === 18446744073709551615);
test([1, 2].slice(1, 1).at(-1) ?? 4 === 4);
test([1, 2].slice(1, 2).map(n => n + 1).at(-1) ?? 4 === 3);
test([3, 4].at([i64(-1)].at(0) ?? 0) ?? 5 === 4);
test([3, 4].at(2) ?? [5, 6].at(-1) ?? 0 === 6);
function main(): void {}`)

  const targets = [[], ['--target', 'wasm32-wasip1']]
  for (const [file, tests] of [
    [sample, 37], ['predicates.blasto', 14], ['slices.blasto', 26], ['at.blasto', 21], [example('prices'), 2], [example('guests'), 3],
  ]) {
    let first
    for (const target of targets) {
      const report = JSON.parse(run(['test', file, '--release', '--coverage', '--json', ...target]))
      assert.equal(report.tests, tests)
      assert.equal(report.ok, true)
      if (first) assert.deepEqual(report, first)
      first = report
    }
  }
  source('budget.blasto', `${searches}
test(budget(999995) === true);
function main(): void {}`)
  for (const target of targets) {
    const report = JSON.parse(run(['test', 'budget.blasto', '--release', '--json', ...target], false))
    assert.equal(report.code, 'runtime')
    assert.match(report.message, /loop limit exceeded/)
  }
  assert.equal(run(['run', example('guests')], true, 'Sam, Lee, Jo\n'), '3\n')
  const docs = JSON.parse(run(['doc', sample, '--json']))
  assert.equal(docs.functions.find(f => f.name === 'price').signature,
    'function price(items: Product[]): u32')
  assert.equal(run(['run', example('prices')]), '9\n')
  run(['build', sample, '--emit=browser', '--function', 'show', '-o', 'kit'])
  const { Blasto } = await import(pathToFileURL(join(cwd, 'kit/blasto.mjs')).href)
  const demo = await Blasto.load(new WebAssembly.Module(readFileSync(join(cwd, 'kit/program.wasm'))))
  assert.equal(demo.show('a🍵b', '🍵'), 'ab abdone')
  assert.equal(demo.show('a', ''), 'Invalid list')
  assert.equal(demo.show(','.repeat(1024), ','), 'Invalid list')
  // Use the same helpers for imported data and for a single guest.
  source('guests.blasto', `interface Invite { name: string; attending: boolean; }
function guestList(saved: string): string {
    if (const guests: Invite[] = JSON.parse(saved)) {
        return guests.filter(confirmed).map(cleanName).join(", ");
    } else {
        return "Check the guest list";
    }
}
function confirmed(guest: Invite): boolean { return guest.attending; }
function cleanName(guest: Invite): string { return guest.name.trim(); }
function main(): void {}`)
  run(['build', 'guests.blasto', '--emit=browser', '--function', 'guestList', '-o', 'guest-kit'])
  const guestKit = await import(pathToFileURL(join(cwd, 'guest-kit/blasto.mjs')).href)
  const guests = await guestKit.Blasto.load(new WebAssembly.Module(readFileSync(join(cwd, 'guest-kit/program.wasm'))))
  assert.equal(guests.guestList(JSON.stringify([
    { name: ' Sam ', attending: true }, { name: 'Lee', attending: false }, { name: ' Zoë', attending: true },
  ])), 'Sam, Zoë')
  assert.equal(guests.guestList('[]'), '')
  assert.equal(guests.guestList('[{"name":"Sam"}]'), 'Check the guest list')
  run(['build', sample, '--emit=browser', '--function', 'price', '-o', 'bad'], false)
  for (const statement of [
    'let names: string[] = "a".split("");',
    'let names: string[] = ",".repeat(1024).split(",");',
    'const s = "a".repeat(524289).replaceAll("a", "é");',
    'const s = "é".repeat(524289);',
    'const s = "x".repeat(-1);',
    'const s = "abc".substr(-1, 1);',
    'const s = "abc".substr(0, -1);',
    'const n = Math.clamp(1, 3, 2);',
    'const s = "".charAt(0);',
    'const s = "x".repeat(1048576) + "!";',
    'const s = [1, 2].map(n => "a".repeat(524289));',
    'const copy = ["é".repeat(524288), "x"].slice(0, 2);',
    'const value = [1].slice(0, 0)[0];',
    'const value = [1].slice(0, [1][1])[0] ?? 7;',
    'const value = [1].at([1][1]) ?? 7;',
    'const items: i64[] = []; const value = items.at(i64(items.length - 1)) ?? 7;',
    'const value = [1].map(n => [n][1]).at(-1) ?? 7;',
    'const items: i64[] = []; const value = items.at(-1) ?? [1][1];',
    'for (let i = 0; i < 999999; i++) {} const copy = [1, 2].slice(0, 2);',
    'const reachedZero = [2, 0].some(n => 6 / n === 1);',
  ]) {
    source('bad.blasto', `function check(): boolean { ${statement} return true; }
test(check() === true);
function main(): void {}`)
    for (const target of targets) {
      const report = JSON.parse(run(['test', 'bad.blasto', '--release', '--json', ...target], false))
      assert.equal(report.code, 'runtime', statement)
    }
  }
  for (const body of [
    'function read(items: u32[]): u32 { items.push(5); return 0; }',
    'function read(items: string[]): string { items.set(0, "new"); return "x"; }',
    'function read(items: u32[]): u32 { items.remove(0); return 0; }',
    'function read(items: u32[]): u32 { return items[0]; } test(read(["a"]) === 1);',
    'function read(): u32 { let v: u32[] = "x".split(","); return v.length; }',
    'function read(): u32 { let v: string[] = "x".split(false); return v.length; }',
    'function read(): u32 { const v = "a".split(","); return v[0]; }',
    'function read(): string { return "a".repeat(); }',
    'function read(): string { return "a".replaceAll(1, "b"); }',
    'interface Item { id: u32; } function read(item: Item): string { return item.toString(); }',
  ]) {
    source('bad.blasto', body + '\nfunction main(): void {}')
    const report = JSON.parse(run(['check', 'bad.blasto', '--json'], false))
    assert.ok(['parse', 'compile'].includes(report.code), body)
  }
  source('scope.blasto', 'function head(items: u32[]): u32 { return items[0]; }\ntest(head([1]) === 1);\nfunction main(): void {}')
  for (const action of ['replay', 'suggest-tests']) {
    const r = JSON.parse(run([action, 'scope.blasto', '--function', 'head', '--json'], false))
    assert.equal(r.code, 'scope')
  }
  // Complete workflow. Filter objects, derive a second array, then fold it.
  // A missing item selects the fallback, but a present 0 does not.
  source('checkout.blasto', [
    'interface Product { name: string; price: u32; }',
    'function checkout(name: string, max: u32): string {',
    '    const cart: Product[] = [{ name: "Tea", price: 4 }, { name: "Bread", price: 2 }];',
    '    cart.push({ name: "Milk", price: 6 });',
    '    const chosen = cart.filter(p => p.price <= max);',
    '    const prices = chosen.map((p: Product) => { return p.price; });',
    '    const sum = prices.reduce((total, price) => total + price, 0);',
    '    const names = chosen.map(p => p.name.toLowerCase()).join(", ");',
    '    const note = names.includes("tea") ? "Tea!" : "No tea";',
    '    return `${name.trim()} ordered ${names} for ${sum}. ${note}`;',
    '}',
    'function main(): void {',
    '    console.log(checkout(" Amy ", 4));',
    '    console.log(checkout("Jo", 1));',
    '    const counts = [0, 1];',
    '    console.log(counts[0] ?? counts[5]);',
    '    console.log(counts[5] ?? 3 + 1);',
    '    console.log(10 - 3 + 2 * 4, ":", 10 - (3 + 2) * 2);',
    '    let greeting = "Hello, " + "AMY".toLowerCase();',
    '    greeting += "!";',
    '    console.log(greeting);',
    '    console.log(`literal \\${raw} {x} // ${`nested ${counts.length}`}`);',
    '}',
  ].join('\n'))
  const checkout = [
    'Amy ordered tea, bread for 6. Tea!',
    'Jo ordered  for 0. No tea',
    '0', '4', '15:0', 'Hello, amy!', 'literal ${raw} {x} // nested 2', '',
  ].join('\n')
  assert.equal(run(['run', 'checkout.blasto', '--release']), checkout)
  run(['build', 'checkout.blasto', '--release', '--target', 'wasm32-wasip1', '-o', 'checkout.wasm'])
  const checkWasm = spawnSync(process.execPath, ['--no-warnings', wasi, 'checkout.wasm'], { cwd, encoding: 'utf8', timeout: 10000 })
  assert.equal(checkWasm.status, 0, checkWasm.stderr)
  assert.equal(checkWasm.stdout, checkout)
  for (const expr of [
    '"Tea" + 1', '1 + "Tea"', 'true + false', '0 + false',
    '[1, 2].map(n => { console.log(n); return n; })',
    '[1, 2].filter(n => n + 1)', '[1, 2].reduce((a, b) => a + b)',
    '[1, 2].reduce((x, x) => x, 0)', '[1, 2].length()',
    '[1, 2].some(n => n)', '[1, 2].every((n, i) => n === i)',
    '[1, 2].find(n => n + 1) ?? 0', '[1, 2].find(n => n > 0) ?? false',
    '[1, 2].some(n => { n++; return true; })',
    '[1, 2].slice(-1, 2)', '[1, 2].slice(0, 4294967296)', '[1, 2].slice(0, 1, 2)',
    '[1, 2].slice(0, 2) ?? 0', 'true.slice(0, 1)', '"Tea".slice(u32(1), 2)',
    'true ? [1].slice(0, 1) : 1 + [1]', 'true ? [1].slice(0, 1) : [false]',
    '[1, 2].at()', '[1, 2].at() ?? 0', '[1, 2].at(1, 2) ?? 0', '[1, 2].at(1.5) ?? 0',
    '[1].at(-1) ?? false', '[1].at(true) ?? 2', '[1].at(u32(0)) ?? 2',
    '[1].at(9223372036854775808) ?? 2', '[1].at(-9223372036854775809) ?? 2',
    '"Tea".at(-1) ?? "No"', 'true.at(0) ?? 0', '[1][-1] ?? 0',
    '[1, 2].toString()', '(42).toString(16)',
    'html.template(`<p>${1}</p>`)', '"x" === 1',
  ]) {
    source('bad.blasto', 'function main(): void { const result = ' + expr + '; }')
    const report = JSON.parse(run(['check', 'bad.blasto', '--json'], false))
    assert.ok(['parse', 'compile'].includes(report.code), expr)
  }
  source('bad.blasto', `function main(): void {
    const items = [1, 2];
    const missing = items.find(n => n > 2);
}`)
  const unguarded = JSON.parse(run(['check', 'bad.blasto', '--json'], false))
  assert.equal(unguarded.line, 3)
  assert.equal(unguarded.column, 27)
  assert.match(unguarded.message, /\?\?/)

  console.log('List arguments, Rust text and math, browser calls and rejected inputs passed.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
