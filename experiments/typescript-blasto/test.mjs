// Trusted examples only. Never pass a model reply to this runner.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'

const dir = mkdtempSync(join(tmpdir(), 'typescript blasto-'))
after(() => rmSync(dir, { recursive: true, force: true }))
const cli = fileURLToPath(new URL('./cli.mjs', import.meta.url))
const wasi = fileURLToPath(new URL('../../tests/wasi.mjs', import.meta.url))
const example = name => readFileSync(new URL(`./examples/${name}.ts`, import.meta.url), 'utf8')

function both(source, cases, ...options) {
  const cwd = mkdtempSync(join(dir, 'build-'))
  writeFileSync(join(cwd, 'main.ts'), source)
  for (const target of ['native', 'wasm32-wasip1']) {
    const native = target === 'native'
    const file = join(cwd, native ? 'program' : 'program.wasm')
    const args = native ? [] : ['--target', target]
    execFileSync(process.execPath, [cli, 'build', 'main.ts', '-o', file, ...args, ...options],
      { cwd, timeout: 60000 })
    for (const [input, expected] of cases) {
      const [cmd, ...prefix] = native ? [file] : [process.execPath, '--no-warnings', wasi, file]
      const result = spawnSync(cmd, [...prefix, ...input], { cwd, timeout: 10000, encoding: 'utf8' })
      if (result.error) throw result.error
      const info = `${target} ${JSON.stringify(input)}\n${result.stderr}`
      if (expected instanceof RegExp) {
        assert.ok(result.status > 0, info)
        assert.match(result.stderr, expected)
        assert.equal(result.stdout, '', info)
      } else {
        assert.equal(result.status, 0, info)
        assert.equal(result.stdout, expected + '\n', info)
      }
    }
  }
}

test('typed helpers, checked multiplication and CLI inputs', () => {
  both(example('total'), [
    [['5', '3'], '15'],
    [['0', '4294967295'], '0'],
    [['4294967295', '2'], /overflow/],
    [['-1', '2'], /expected argument price/],
    [[], /expected argument price/],
  ])
})

test('for...of over an array argument and a typed accumulator', () => {
  both(example('prices'), [[['0'], '0'], [['5'], '2'], [['6'], '3']])
})

test('counted for, while and exact integer literals', () => {
  both(`function main(n: u32): void {
    let total: u32 = 0;
    for (let i = 0; i < n; i++) {
        total += i;
    }
    while (total > 4) {
        total -= 4;
    }
    const big: u64 = 9007199254740993;
    console.log(big, " ", total);
}`, [[['0'], '9007199254740993 0'], [['5'], '9007199254740993 2']])
})

test('missing array items differ from zero, false and empty text', () => {
  // At i = 0 the fallback would divide by zero if evaluated eagerly.
  both(`function main(i: u32): void {
    const counts: u32[] = [0, 7];
    const flags = [false, true];
    const labels = ["", "hot"];
    const empty: string[] = [];
    console.log(counts.length);
    console.log(empty[i] ?? "missing");
    console.log(counts[i] ?? (18 / i));
    console.log(flags[i] ?? true);
    console.log(labels[i] ?? "gone");
}`, [
    [['0'], '2\nmissing\n0\nfalse\n'],
    [['1'], '2\nmissing\n7\ntrue\nhot'],
    [['2'], '2\nmissing\n9\ntrue\ngone'],
  ])
})

test('the two API spellings agree on text, branches and ternaries', () => {
  const cases = [[['  Tea  '], 'TEA'], [['é'], 'other'], [[''], 'empty']]
  both(`function main(name: string): void {
    const label: string = name.trim();
    const ready: boolean = label.startsWith("T");
    if (ready) {
        console.log(label.toUpperCase());
    } else {
        console.log(label === "" ? "empty" : "other");
    }
}`, cases)
  both(`function main(name: string): void {
    const label: string = text.trim(name);
    const ready: boolean = text.starts_with(label, "T");
    if (ready) {
        print(text.upper(label));
    } else {
        print(label === "" ? "empty" : "other");
    }
}`, cases, '--api', 'syntax')
})

test('syntax errors, unsupported features and type errors point to original source', () => {
  for (const [line, location, ...options] of [
    ['console.log("ok";', /bad\.ts:4:21/],
    ['const amount: u32 = "no";', /bad\.ts:4\b/],
    ['const bytes: u8[] = [256];', /bad\.ts:4:26\b/],
    ['items = [2, 3];', /bad\.ts:4\b/],
    ['if (42) { console.log(1); }', /bad\.ts:4\b/],
    ['const price: number = 2;', /bad\.ts:4:\d+/],
    ['console.log(items[0]);', /bad\.ts:4:\d+.*\?\?/],
    ['console.log(items?.length);', /bad\.ts:4:\d+/],
    ['eval("throw 1");', /bad\.ts:4:\d+/],
    ['console.log(2);', /bad\.ts:4:\d+/, '--api', 'syntax'],
  ]) {
    writeFileSync(join(dir, 'bad.ts'), `function main(): void {
    // This comment moves the error away from the generated line.
    const items = [1, 2];
    ${line}
}`)
    const result = spawnSync(process.execPath, [cli, 'check', 'bad.ts', ...options],
      { cwd: dir, encoding: 'utf8', timeout: 10000 })
    if (result.error) throw result.error
    assert.ok(result.status > 0, line)
    assert.match(result.stderr, location)
    assert.doesNotMatch(result.stderr, /\.blasto:\d+/)
  }
})

test('code generation diagnostics and source protection', () => {
  const input = join(dir, 'unsafe.ts')
  const source = 'function main(): void {\n\n    // bad divisor\n    console.log(1 / 0);\n}'
  writeFileSync(input, source)
  for (const [output, error] of [[join(dir, 'bad'), /unsafe\.ts:4:5:/], [input, /source file/]]) {
    const build = spawnSync(process.execPath, [cli, 'build', input, '-o', output], { encoding: 'utf8' })
    assert.ok(build.status > 0)
    assert.match(build.stderr, error)
    assert.equal(readFileSync(input, 'utf8'), source)
  }
})

test('unsupported syntax fails closed', async () => {
  const { lower } = await import('./lower.mjs')
  for (const body of [
    'if (true) const x = 1;',
    'for (let i = 0; i < 2; i += step) { const step = 1; }',
    'for (let i = 0; i < 2; i++) { continue; }',
    'const xs = [true]; console.log(xs[0] ?? true || false);',
    'const x = 1; const x = 2;',
    'const x = undefined;',
    'console?.log(1);',
    'let f = () => 1;',
    'print(1);',
    'const x: any = 2;',
    'console.log(1.5);'
  ]) {
    assert.throws(() => lower('function main(): void { ' + body + ' }', 'reject.ts'), /reject\.ts:1:/, body)
  }
  assert.throws(() => lower('function main(this: u32): void {}', 'this.ts'), /this\.ts:1:/)
})
