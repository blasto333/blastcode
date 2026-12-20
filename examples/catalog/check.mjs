// Run the same price history locally, including the browser and Worker adapters.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { checkOutput, cli, compile, workerFor } from '../../tests/contract/targets.mjs'

const source = fileURLToPath(new URL('price.blasto', import.meta.url))
const dir = mkdtempSync(join(tmpdir(), 'blasto-catalog-'))
try {
  execFileSync(cli, ['test', source], { timeout: 90000 })
  const commands = compile(source, dir)
  const worker = await workerFor(source, join(dir, 'worker'), '/price')
  assert.deepEqual(worker.routes, [{
    method: 'GET', path: '/price', field: 'price', result: 'string', params: [{ name: 'item', max: 3 }],
  }])
  const page = join(dir, 'page')
  execFileSync(cli, ['build', source, '--release', '--emit=browser', '--function', 'lookup', '-o', page],
    { timeout: 90000 })
  const { Blasto } = await import(pathToFileURL(join(page, 'blasto.mjs')))
  const browser = await Blasto.load(new WebAssembly.Module(readFileSync(join(page, 'program.wasm'))))
  assert.deepEqual(Object.keys(browser), ['lookup'])

  for (const [bin, ...prefix] of commands) {
    function reject(args, status) {
      const result = spawnSync(bin, [...prefix, ...args], { encoding: 'utf8', timeout: 10000 })
      assert.equal(result.status, status, bin + ' ' + args.join(' '))
      assert.equal(result.stdout, '')
      if (status === 1) assert.match(result.stderr, /Choose item 1, 2 or 3/)
    }
    for (const args of [[], ['2', '1'], ['-1'], ['2.5']]) reject(args, 2)
    for (const item of ['0', '4']) reject([item], 1)
  }
  for (const query of ['', 'item=4', 'item=-1', 'item=2.5', 'item=2&item=1', 'item=2&extra=1']) {
    assert.equal((await worker.request(query)).status, 400, query)
  }
  for (const args of [[], [2, 1], [2.5], ['2']]) {
    assert.throws(() => browser.lookup(...args), TypeError)
  }
  for (const item of [-1, 4]) assert.throws(() => browser.lookup(item), RangeError)

  // Zero fits u32 and the route maximum. The helper checks the lower bound.
  for (const [item, price] of [[0, 'invalid'], [1, '500'], [2, '0'], [3, 'missing']]) {
    const response = await worker.request('item=' + item)
    assert.equal(response.status, 200)
    assert.deepEqual(await response.json(), { price })
    assert.equal(browser.lookup(item), price)
    if (item !== 0) checkOutput(commands, [item], price)
  }
  console.log('Native, WASI, Worker and browser agree on priced, free and missing items.')
} finally {
  rmSync(dir, { recursive: true, force: true })
}
