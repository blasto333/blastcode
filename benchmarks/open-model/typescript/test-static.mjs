import assert from 'node:assert/strict'
import test from 'node:test'
import ts from 'typescript'
import { check } from './static.mjs'

const params = [['n', 'number']]
const assess = source => check({ source, params })
const example = 'function main(n: number): void { console.log([n].at(0)); }'

test('strict TypeScript with ES2022 and DOM, without execution', () => {
  assert.equal(assess('throw new Error("must never run");\n' + example).correct, true)
  assert.equal(check({
    params: [['s', 'string'], ['ok', 'boolean']],
    source: 'function main(s: string, ok: boolean): void { if (ok) console.log(s.trim()); }'
  }).correct, true)
  const invalid = assess('function main(n: number): void {\n  let s: string = null;\n}')
  assert.match(invalid.detail, /^2:\d+ TS2322 /)
  assert.equal(invalid.correct, false)
  assert.equal(invalid.types, true)
  for (const code of ['function main(n): void {}', 'const v = ;', 'process.exit()', '[1].toSorted()'])
    assert.equal(assess(code).checked, false, code)
})

test('legal TypeScript can fail the exact main contract', () => {
  for (const code of [
    'const n = 1;',
    'function main(n: any): void {}',
    'function main(n: number) {}',
    'function main(n: number): number { return n }',
    'function main(n?: number): void {}',
    'function main(n: number = 5): void {}',
    'declare function main(n: number): void;',
    'function main<T>(n: number): void {}',
    'function main(n: number): void; function main(n: number): void {}'
  ]) {
    const result = assess(code)
    assert.ok(result.checked && !result.types && !result.correct, code)
  }
  const wrong = assess('function main(k: number): void {}')
  assert.ok(wrong.checked && wrong.types && !wrong.names && !wrong.correct)
  const reordered = check({
    params: [['a', 'string'], ['b', 'boolean']],
    source: 'function main(b: boolean, a: string): void {}'
  })
  assert.ok(reordered.checked && !reordered.types && !reordered.names && !reordered.correct)
})

test('reference, module and suppression attempts stay inside the virtual host', t => {
  for (const method of ['readFile', 'fileExists', 'readDirectory', 'writeFile'])
    t.mock.method(ts.sys, method, () => assert.fail('Unexpected TypeScript filesystem access'))
  for (const line of [
    '/// <reference path="../example.ts" />',
    '/// <reference types="node" />',
    '/// <reference lib="esnext" />',
    '// @ts-ignore', '// @ts-expect-error', '// @ts-nocheck',
    'import "example";', 'void import("example");', 'export {};',
    'type X = import("example").T;', 'declare module "example" {}'
  ]) {
    const result = assess(line + '\n' + example)
    assert.ok(!result.checked && !result.correct, line)
    assert.match(result.detail, /disallowed/)
  }
  assert.equal(assess('console.log("@ts-ignore");\n' + example).correct, true)
})

test('answers cannot share globals or extend the next answer’s DOM', () => {
  const declaration = 'interface Window { shared: number } const local = window.shared;'
  assert.equal(assess(declaration + example).correct, true)
  assert.equal(assess('console.log(window.shared);' + example).checked, false)
  assert.equal(assess('console.log(local);' + example).checked, false)
  assert.equal(assess(example).correct, true)
})

import { repair } from './repair.mjs'

test('only the expression of one console.log may change in a complete answer', () => {
  const starter = 'function main(k: i32): void { console.log(k + 1); }'
  const expected = starter.replace('k + 1', 'k % 2')
  assert.equal(repair(expected.replace('; }', '\n}'), starter), expected)
  const quoted = starter.replace('k + 1', '"a b"')
  assert.equal(repair(quoted, quoted.replace('a b', 'ab')), quoted)
  for (const reply of [starter, starter.replace('k + 1', 'k+1'), starter.replace('k + 1', 'k /* fix */+1'),
    expected + 'console.log(1);', 'k % 2', expected.replace('i32', 'u8'),
    expected.replace('k % 2', 'k = 4'), expected.replace('k % 2', 'k, k'), expected.replace('console.log', 'print'),
    expected.replace('k % 2', 'k++'), expected.replace('k % 2', 'other(k)')])
    assert.equal(repair(reply, starter), null, reply)
})
