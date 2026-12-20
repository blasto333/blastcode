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
    'array.map': '[2,4,6]', 'array.filter': '[2,3]', 'array.reduce': '6', 'array.includes': 'true',
    'string.length': '4', 'string.charAt': 'é', 'string.substr': 'fé',
    'Math.abs': '3', 'Math.clamp': '10', 'Math.max': '7', 'Math.min': '4',
    'string.bytes': '5', 'string.chars': '4', 'string.includes': 'true', 'string.endsWith': 'true',
    'array.join': 'Tea time', 'string.toLowerCase': 'tea', 'string.repeat': 'HiHi', 'string.replaceAll': 'Coffee',
    'string.slice': 'fé', 'string.split': '2', 'string.startsWith': 'true',
    'string.stripPrefix': 'tea', 'string.stripSuffix': 'Iced', 'string.trim': 'Tea', 'string.toUpperCase': 'TEA',
  }
  assert.deepEqual(catalog.functions.map(f => f.name), Object.keys(expected).sort())
  const lines = catalog.functions.map(({ name, example }) => {
    assert.ok(help.includes(example), name)
    if (name === 'JSON.parse') return example + ' console.log(prices.length);'
    if (name === 'string.split') return example + ' console.log(items.length);'
    return 'console.log(' + example + ');'
  })
  source('catalog.blasto', 'function main(): void {\n' + lines.join('\n') + '\n}')
  const output = catalog.functions.map(f => expected[f.name] + '\n').join('')
  assert.equal(run(['run', 'catalog.blasto']), output)
  run(['build', 'catalog.blasto', '--target', 'wasm32-wasip1', '-o', 'catalog.wasm'])
  const wasi = fileURLToPath(new URL('./wasi.mjs', import.meta.url))
  const wasm = spawnSync(process.execPath, ['--no-warnings', wasi, 'catalog.wasm'], { cwd, encoding: 'utf8', timeout: 10000 })
  assert.equal(wasm.status, 0, wasm.stderr)
  assert.equal(wasm.stdout, output)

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
  source('line.blasto', 'function main(n: u32): void { console.log("Next ", n + 1); }')
  const failed = spawnSync(cli, ['run', 'line.blasto', '--release', '--', '4294967295'], { cwd, encoding: 'utf8', timeout: 60000 })
  assert.ifError(failed.error)
  assert.ok(failed.status > 0)
  assert.match(failed.stderr, /overflow/)
  assert.equal(failed.stdout, '')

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

function main(): void {}`)
  const targets = [[], ['--target', 'wasm32-wasip1']]
  for (const [file, tests] of [[sample, 23], [example('prices'), 2], [example('guests'), 3]]) {
    let first
    for (const target of targets) {
      const report = JSON.parse(run(['test', file, '--release', '--coverage', '--json', ...target]))
      assert.equal(report.tests, tests)
      assert.equal(report.ok, true)
      if (first) assert.deepEqual(report, first)
      first = report
    }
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
    'html.template(`<p>${1}</p>`)', '"x" === 1',
  ]) {
    source('bad.blasto', 'function main(): void { const result = ' + expr + '; }')
    const report = JSON.parse(run(['check', 'bad.blasto', '--json'], false))
    assert.ok(['parse', 'compile'].includes(report.code), expr)
  }

  console.log('List arguments, Rust text and math, browser calls and rejected inputs passed.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
