// Only these trusted fixtures are compiled and run here.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { lower } from './lower.mjs'

const cli = fileURLToPath(new URL('./cli.mjs', import.meta.url))
const wasi = fileURLToPath(new URL('../../tests/wasi.mjs', import.meta.url))

const source = `function first(limit: u32): u32 {
    for (const item of [1, 4, 7]) {
        for (let i = 0; i < 2; i++) {
            if (item + i >= limit) return item + i;
        }
    }
    return 0;
}

function label(n: u32): string {
    if (n == 0) return "none";
    else if (n != 1) return "many";
    else return "one";
}

function show(text: string, n: u32): void {
    if (text == "") {
        console.log("empty");
        return;
    }
    let line = text + ":" + n;
    line += "!";
    console.log(\`\${line} \${label(n)} \${n > 0}\`);
}

function main(n: u32, text: string): void {
    const first = first(n);
    const str = ["Hi", text.trim()].join("");
    show(text.trim(), first);
    console.log(str.length);
}`

test('branch returns, print helpers, text and separate helper names on Linux and WASI', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'expanded-'))
  t.after(() => rmSync(cwd, { recursive: true, force: true }))
  writeFileSync(join(cwd, 'show.ts'), source)
  const run = (cmd, ...args) => execFileSync(cmd, args, { cwd, timeout: 60000, encoding: 'utf8' })
  for (const [file, ...flags] of [['show'], ['show.wasm', '--target', 'wasm32-wasip1']]) {
    run(process.execPath, cli, 'build', 'show.ts', '--expanded', '-o', file, ...flags)
    const program = flags.length ? [process.execPath, '--no-warnings', wasi, file] : [join(cwd, file)]
    assert.equal(run(...program, '0', 'é'), 'é:1! one true\n3\n')
    assert.equal(run(...program, '3', ' Jo '), 'Jo:4! many true\n4\n')
    assert.equal(run(...program, '9', 'B'), 'B:0! none false\n3\n')
    assert.equal(run(...program, '1', ''), 'empty\n2\n')
  }
})

test('expansion is opt-in for both API spellings', () => {
  const small = 'function main(text: string): void { print(`! ${text.trim(text)}`); }'
  assert.throws(() => lower(small, 'seed.ts', 'syntax'))
  assert.throws(() => lower(source, 'seed.ts'))
  assert.match(lower(small, 'seed.ts', 'syntax', true).code, /text\.join\(\["! ", text\.trim\(text\)/)
  assert.throws(() => lower(small, 'seed.ts', 'familiar', true))
})

test('reject missing results, unbounded expansion and unsupported conversions', () => {
  for (const code of [
    'function pick(x: boolean): u32 { if (x) return 2; } function main(): void {}',
    'function f(): void { f(); } function main(): void { f(); }',
    'function main(): void { console.log(`bad: ${[1, 2]}`); }',
    'function main(): void { const a = [1]; console.log(`${a[3]}`); }',
    'function main(): void { const __tsResult = 1; }',
    'function f(): void {} function main(): void { f(); console.log(f()); }',
    'function main(): void { return 1; }'
  ]) assert.throws(() => lower(code, 'bad.ts', 'familiar', true), /bad\.ts:1:/, code)
})

test('equality remains typed and branch diagnostics point to the return', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'expanded-'))
  t.after(() => rmSync(cwd, { recursive: true, force: true }))
  writeFileSync(join(cwd, 'bad.ts'), `function match(n: u32): boolean {
    if (n == 0) return true;
    return n == "1";
}
function main(): void {}`)
  const r = spawnSync(process.execPath, [cli, 'check', 'bad.ts', '--expanded'],
    { cwd, timeout: 10000, encoding: 'utf8' })
  assert.ok(r.status > 0, r.stderr)
  assert.match(r.stderr, /bad\.ts:3:5:/)
})
