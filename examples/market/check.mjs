// Compile the entry file unchanged. Each target must use the same prices module.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { checkOutput, cli, compile, workerFor } from '../../tests/contract/targets.mjs'

const source = fileURLToPath(new URL('main.blasto', import.meta.url))
const dir = mkdtempSync(join(tmpdir(), 'blasto-market-'))
try {
  execFileSync(cli, ['test', source], { timeout: 90000 })
  const commands = compile(source, dir)
  const worker = await workerFor(source, join(dir, 'worker'), '/apples')
  assert.deepEqual(worker.routes, [{
    method: 'GET', path: '/apples', field: 'cents', result: 'u32', params: [{ name: 'bags', min: 1, max: 6 }],
  }])

  const page = join(dir, 'page')
  execFileSync(cli, ['build', source, '--release', '--emit=browser', '--function', 'apples', '-o', page],
    { timeout: 90000 })
  const adapter = join(page, 'blasto.mjs')
  const wasm = readFileSync(join(page, 'program.wasm'))
  for (const artifact of [wasm, readFileSync(adapter)]) {
    // Neither the unused library helper nor the command-line message belongs on the page.
    for (const text of ['South gate stall', 'Choose 1 to 6 bags.']) assert.ok(!artifact.includes(text), text)
  }
  const { Blasto } = await import(pathToFileURL(adapter))
  const browser = await Blasto.load(new WebAssembly.Module(wasm))
  assert.deepEqual(Object.keys(browser), ['apples'])

  for (const bags of [0, 7]) {
    for (const [bin, ...args] of commands) {
      const call = spawnSync(bin, [...args, String(bags)], { encoding: 'utf8', timeout: 10000 })
      assert.equal(call.status, 1)
      assert.equal(call.stdout, '')
      assert.match(call.stderr, /Choose 1 to 6 bags/)
    }
    assert.equal((await worker.request('bags=' + bags)).status, 400)
    assert.throws(() => browser.apples(bags), RangeError)
  }

  for (const bags of [1, 2, 3, 4, 5, 6]) {
    const cents = bags * 125
    checkOutput(commands, [bags], String(cents))
    const response = await worker.request('bags=' + bags)
    assert.equal(response.status, 200)
    assert.deepEqual(await response.json(), { cents })
    assert.equal(browser.apples(bags), cents)
  }
  console.log('All six orders match on native, WASI, Worker and browser builds.')
} finally {
  rmSync(dir, { recursive: true, force: true })
}
