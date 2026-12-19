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
    'json.decode': '3', 'json.encode': '[4,3,2]', len: '3',
    'math.abs': '3', 'math.clamp': '10', 'math.max': '7', 'math.min': '4',
    'text.bytes': '5', 'text.chars': '4', 'text.contains': 'true', 'text.ends_with': 'true',
    'text.join': 'Tea time', 'text.lower': 'tea', 'text.repeat': 'HiHi', 'text.replace': 'Coffee',
    'text.slice': 'fé', 'text.split': '2', 'text.starts_with': 'true',
    'text.strip_prefix': 'tea', 'text.strip_suffix': 'Iced', 'text.trim': 'Tea', 'text.upper': 'TEA',
  }
  assert.deepEqual(catalog.functions.map(f => f.name), Object.keys(expected).sort())
  const lines = catalog.functions.map(({ name, example }) => {
    assert.ok(help.includes(example), name)
    if (name === 'json.decode') return example + ' print(len(prices));'
    if (name === 'text.split') return example + ' print(len(items));'
    return 'print(' + example + ');'
  })
  source('catalog.blasto', 'fn main() {\n' + lines.join('\n') + '\n}')
  const output = catalog.functions.map(f => expected[f.name] + '\n').join('')
  assert.equal(run(['run', 'catalog.blasto']), output)
  run(['build', 'catalog.blasto', '--target', 'wasm32-wasip1', '-o', 'catalog.wasm'])
  const wasi = fileURLToPath(new URL('./wasi.mjs', import.meta.url))
  const wasm = spawnSync(process.execPath, ['--no-warnings', wasi, 'catalog.wasm'], { cwd, encoding: 'utf8', timeout: 10000 })
  assert.equal(wasm.status, 0, wasm.stderr)
  assert.equal(wasm.stdout, output)

  // Only run the exact reviewed correction. Never execute arbitrary suggestions.
  const original = `fn main(name: str) {
    let clean: str = name.strip()
    let mut seats: u32 = 2;
    seats += 1;
    let vip: bool = clean.startsWith("A");
    print(clean.to_ascii_uppercase(), " ", seats, " ", vip)
}`
  const corrected = `fn main(name: str) {
    let clean: str = text.trim(name);
    let mut seats: u32 = 2;
    seats = seats + 1;
    let vip: bool = text.starts_with(clean, "A");
    print(text.upper(clean), " ", seats, " ", vip)
}`
  source('guest.blasto', original)
  const preview = JSON.parse(run(['check', 'guest.blasto', '--json', '--suggest', '--save-as', 'copy.blasto'], false))
  assert.equal(preview.saved_copy, 'copy.blasto')
  assert.equal(preview.edits.length, 5)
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
  source('line.blasto', 'fn main(n: u32) { print("Gate ", n, " open=", n > 0, " {}") }')
  assert.equal(run(['run', 'line.blasto', '--', '7']), 'Gate 7 open=true {}\n')
  run(['build', 'line.blasto', '--target', 'wasm32-wasip1', '-o', 'line.wasm'])
  const line = spawnSync(process.execPath, ['--no-warnings', wasi, 'line.wasm', '7'], { cwd, encoding: 'utf8', timeout: 10000 })
  assert.equal(line.status, 0, line.stderr)
  assert.equal(line.stdout, 'Gate 7 open=true {}\n')
  source('line.blasto', 'fn main(n: u32) { print("Next ", n + 1) }')
  const failed = spawnSync(cli, ['run', 'line.blasto', '--release', '--', '4294967295'], { cwd, encoding: 'utf8', timeout: 60000 })
  assert.ifError(failed.error)
  assert.ok(failed.status > 0)
  assert.match(failed.stderr, /overflow/)
  assert.equal(failed.stdout, '')

  const sample = 'helpers.blasto'
  source(sample, `record Product { name: str, price: u32 }
fn show(input: str, separator: str) -> str !pure {
    let mut result = "";
    if let mut items: [str] = text.split(input, separator) {
        let first = label(items);
        items.push("done");
        result = text.join([first, " ", label(items)]);
    } else {
        result = "Invalid list";
    }
    result
}

fn label(names: [str]) -> str !pure { text.join(names) }

fn price(items: [Product]) -> u32 !pure {
    let mut sum = 0;
    for item in items { sum = sum + item.price; }
    sum
}

fn cart(saved: str) -> u32 !pure {
    let mut items: [Product] = json.decode(saved);
    let before = price(items);
    items.push(Product(name: "Soup", price: 3));
    price(items) - before
}

fn labels() -> str !pure {
    let mut names: [str] = text.split("a🍵b🍵", "🍵");
    json.encode(names)
}

fn selected(flags: [bool]) -> bool !pure { flags[0] }
fn count(numbers: [u8]) -> u32 !pure { len(numbers) }
fn forward(numbers: [u8]) -> u32 !pure { count(numbers) }

test selected([true, false]) == true
test forward([1, 2]) == 2
test cart("[]") == 3
test cart("""[{"name":"Tea","price":4}]""") == 3
test labels() == """["a","b",""]"""
test show("a,b", ",") == "ab abdone"
test show("a", "") == "Invalid list"
test show(text.repeat(",", 1024), ",") == "Invalid list"
test text.chars("é🍵") == 2
test text.bytes("é🍵") == 6
test text.slice("aé🍵", 1, 2) == "é🍵"
test text.slice("é", 9223372036854775807, 1) == ""
test text.slice("é", 0, 9223372036854775807) == "é"
test text.replace("aaaaa", "aa", "x") == "xxa"
test text.replace("🍵", "", "-") == "🍵"
test text.repeat("", 9223372036854775807) == ""
test text.chars(text.repeat("é", 524288)) == 524288
test text.bytes(text.replace(text.repeat("a", 524288), "a", "é")) == 1048576
test math.clamp(-8, 0, 10) == 0
test math.clamp(2, 0, 10) == 2
test math.clamp(12, 0, 10) == 10

fn main() {}`)
  const targets = [[], ['--target', 'wasm32-wasip1']]
  for (const [file, tests] of [[sample, 21], [example('prices'), 2], [example('guests'), 3]]) {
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
    'fn price(items: [Product]) -> u32 !pure')
  assert.equal(run(['run', example('prices')]), '9\n')
  run(['build', sample, '--emit=browser', '--function', 'show', '-o', 'kit'])
  const { Blasto } = await import(pathToFileURL(join(cwd, 'kit/blasto.mjs')).href)
  const demo = await Blasto.load(new WebAssembly.Module(readFileSync(join(cwd, 'kit/program.wasm'))))
  assert.equal(demo.show('a🍵b', '🍵'), 'ab abdone')
  assert.equal(demo.show('a', ''), 'Invalid list')
  assert.equal(demo.show(','.repeat(1024), ','), 'Invalid list')
  run(['build', sample, '--emit=browser', '--function', 'price', '-o', 'bad'], false)
  for (const statement of [
    'let mut names: [str] = text.split("a", "");',
    'let mut names: [str] = text.split(text.repeat(",", 1024), ",");',
    'let s = text.replace(text.repeat("a", 524289), "a", "é");',
    'let s = text.repeat("é", 524289);',
    'let s = text.repeat("x", -1);',
    'let s = text.slice("abc", -1, 1);',
    'let s = text.slice("abc", 0, -1);',
    'let n = math.clamp(1, 3, 2);',
  ]) {
    source('bad.blasto', `fn check() -> bool !pure { ${statement} true }\ntest check() == true\nfn main() {}`)
    for (const target of targets) {
      const report = JSON.parse(run(['test', 'bad.blasto', '--release', '--json', ...target], false))
      assert.equal(report.code, 'runtime', statement)
    }
  }
  for (const body of [
    'fn read(items: [u32]) -> u32 !pure { items.push(5); 0 }',
    'fn read(items: [str]) -> str !pure { items.set(0, "new"); "x" }',
    'fn read(items: [u32]) -> u32 !pure { items.remove(0); 0 }',
    'fn read(items: [u32]) -> u32 !pure { items[0] } test read(["a"]) == 1',
    'fn read() -> u32 !pure { let mut v: [u32] = text.split("x", ","); len(v) }',
    'fn read() -> u32 !pure { let mut v: [str] = text.split("x", false); len(v) }',
    'fn read() -> u32 !pure { let v = text.split("a", ","); len(v) }',
    'fn read() -> str !pure { text.repeat("a") }',
    'fn read() -> str !pure { text.replace("a", 1, "b") }',
  ]) {
    source('bad.blasto', body + '\nfn main() {}')
    const report = JSON.parse(run(['check', 'bad.blasto', '--json'], false))
    assert.ok(['parse', 'compile'].includes(report.code), body)
  }
  source('scope.blasto', 'fn head(items: [u32]) -> u32 !pure { items[0] }\ntest head([1]) == 1\nfn main() {}')
  for (const action of ['replay', 'suggest-tests']) {
    const r = JSON.parse(run([action, 'scope.blasto', '--function', 'head', '--json'], false))
    assert.equal(r.code, 'scope')
  }
  console.log('List arguments, Rust text and math, browser calls and rejected inputs passed.')
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
