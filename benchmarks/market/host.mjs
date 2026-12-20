// Use the compiled adapters locally. No server or Cloudflare account is needed.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [target, dir, mode] = process.argv.slice(2)
const wasm = pathToFileURL(join(dir, 'program.wasm'))
let order
if (target === 'browser') {
  const { Blasto } = await import(pathToFileURL(join(dir, 'blasto.mjs')))
  const page = await Blasto.load(new WebAssembly.Module(readFileSync(wasm)))
  order = page.apples
} else {
  assert.equal(target, 'worker')
  // Supply the static Wasm import normally provided by Wrangler.
  const hooks = registerHooks({
    load(url, context, next) {
      if (url !== wasm.href) return next(url, context)
      return { format: 'module', shortCircuit: true, source: `
        import { readFileSync } from 'node:fs'
        export default new WebAssembly.Module(readFileSync(new URL(import.meta.url)))` }
    },
  })
  const { default: worker } = await import(pathToFileURL(join(dir, 'worker.mjs')))
  hooks.deregister()
  order = async bags => {
    const response = await worker.fetch(new Request('https://example.test/apples?bags=' + bags))
    assert.equal(response.status, 200)
    return (await response.json()).cents
  }
}
if (mode !== 'loaded') {
  console.log(await order(Number(mode)))
} else {
  const samples = []
  for (let i = 0; i < 25; i++) {
    const start = performance.now()
    for (let bags = 1; bags <= 6; bags++) assert.equal(await order(bags), bags * 125)
    if (i >= 5) samples.push((performance.now() - start) / 6)
  }
  console.log(JSON.stringify(samples))
}
