// Run the same price history locally, including the browser and Worker adapters.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { checkOutput, cli, compile, workerFor } from '../../tests/contract/targets.mjs'

const source = fileURLToPath(new URL('price.blasto', import.meta.url))

function reject([bin, ...prefix], args, status, reason) {
  const result = spawnSync(bin, [...prefix, ...args], { encoding: 'utf8', timeout: 10000 })
  assert.equal(result.status, status, [bin, ...prefix, ...args].join(' '))
  assert.equal(result.stdout, '')
  if (reason) assert.match(result.stderr, reason)
}

const dir = mkdtempSync(join(tmpdir(), 'blasto-catalog-'))
try {
  execFileSync(cli, ['test', source], { timeout: 90000 })
  const commands = compile(source, dir)
  const worker = await workerFor(source, join(dir, 'worker'), '/price')
  assert.deepEqual(worker.routes, [{
    method: 'GET', path: '/price', field: 'price', result: 'string', params: [{ name: 'item', min: 1, max: 3 }],
  }])
  const page = join(dir, 'page')
  execFileSync(cli, ['build', source, '--release', '--emit=browser', '--function', 'lookup', '-o', page],
    { timeout: 90000 })
  const { Blasto } = await import(pathToFileURL(join(page, 'blasto.mjs')))
  const browser = await Blasto.load(new WebAssembly.Module(readFileSync(join(page, 'program.wasm'))))
  assert.deepEqual(Object.keys(browser), ['lookup'])

  // Bypass both JS adapters. The Worker's first argument selects route zero.
  const wasi = fileURLToPath(new URL('../../tests/wasi.mjs', import.meta.url))
  const raw = (folder, ...args) => [process.execPath, '--no-warnings', wasi, join(dir, folder, 'program.wasm'), ...args]
  const workerWasm = raw('worker', '0')
  const browserWasm = raw('page')
  for (const command of commands) {
    for (const args of [[], ['2', '1'], ['-1'], ['2.5']]) reject(command, args, 2)
    for (const item of ['0', '4']) reject(command, [item], 1, /Choose item 1, 2 or 3/)
  }
  for (const item of ['0', '4']) {
    reject(workerWasm, [item], 2)
    reject(browserWasm, [item], 1)
  }
  for (const query of ['', 'item=0', 'item=4', 'item=-1', 'item=2.5', 'item=2&item=1', 'item=2&extra=1']) {
    assert.equal((await worker.request(query)).status, 400, query)
  }
  for (const args of [[], [2, 1], [2.5], ['2']]) {
    assert.throws(() => browser.lookup(...args), TypeError)
  }
  for (const item of [-1, 0, 4]) assert.throws(() => browser.lookup(item), RangeError)

  for (const [item, price] of [[1, '500'], [2, '0'], [3, 'missing']]) {
    const response = await worker.request('item=' + item)
    assert.equal(response.status, 200)
    assert.deepEqual(await response.json(), { price })
    assert.equal(browser.lookup(item), price)
    checkOutput([...commands, workerWasm, browserWasm], [item], price)
  }
  console.log('Native, WASI, Worker and browser agree on priced, free and missing items.')
} finally {
  rmSync(dir, { recursive: true, force: true })
}
