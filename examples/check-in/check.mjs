// One reviewed calculation, four ways to call it. No live Worker or paid services.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { compile, checkOutput, workerFor } from '../../tests/contract/targets.mjs'

const local = path => fileURLToPath(new URL(path, import.meta.url))
const source = local('room.blasto')
const dir = mkdtempSync(join(tmpdir(), 'blasto-check-in-'))
try {
  const commands = compile(source, dir)
  const worker = await workerFor(source, join(dir, 'worker'), '/seats')
  assert.deepEqual(worker.routes, [{
    method: 'GET', path: '/seats', field: 'left', result: 'u32', params: [{ name: 'guests', max: 5 }],
  }])
  const page = join(dir, 'page')
  execFileSync(process.execPath, [local('browser.mjs'), page], { timeout: 180000 })
  const { Blasto } = await import(pathToFileURL(join(page, 'blasto.mjs')))
  const bytes = readFileSync(join(page, 'program.wasm'))
  for (const file of [bytes, readFileSync(join(page, 'blasto.mjs'))]) {
    assert.ok(!file.includes('/seats') && !file.includes('Only five people fit'))
  }
  const room = await Blasto.load(new WebAssembly.Module(bytes))
  assert.deepEqual(Object.keys(room), ['remaining'])
  const results = []
  for (const [guests, expected] of [5, 4, 3, 2, 1, 0].entries()) {
    const response = await worker.request('guests=' + guests)
    assert.equal(response.status, 200)
    assert.deepEqual(await response.json(), { left: expected })
    const actual = room.remaining(guests)
    assert.equal(actual, expected)
    checkOutput(commands, [guests], actual)
    if (guests === 0) results.push({ id: 'start', actual })
    if (guests === 2) results.push({ id: 'two', actual })
  }
  // No accidental wraparound or duplicate guest fields.
  for (const query of ['guests=6', 'guests=-1', 'guests=1&guests=2', 'guests=2&extra=1', 'guests=2.5', '']) {
    assert.equal((await worker.request(query)).status, 400)
  }
  const next = await worker.request('guests=2')
  assert.equal(next.status, 200)
  assert.deepEqual(await next.json(), { left: 3 })
  for (const [bin, ...prefix] of commands) {
    for (const args of [[], ['2', '1'], ['-1'], ['2.5']]) {
      const invalid = spawnSync(bin, [...prefix, ...args], { encoding: 'utf8', timeout: 10000 })
      assert.equal(invalid.status, 2)
      assert.equal(invalid.stdout, '')
    }
    const result = spawnSync(bin, [...prefix, '6'], { encoding: 'utf8', timeout: 10000 })
    assert.equal(result.status, 1)
    assert.equal(result.stdout, '')
    assert.match(result.stderr, /Only five people fit/)
  }
  for (const args of [[], [2, 1], [6], [-1], [2.5], ['2']]) {
    assert.throws(() => room.remaining(...args))
  }
  assert.equal(room.remaining(2), 3)
  console.log(JSON.stringify({ version: 1, operation: 'room.seats.v1', revision: 1, results }))
} finally {
  rmSync(dir, { recursive: true, force: true })
}
