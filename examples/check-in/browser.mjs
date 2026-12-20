import { mkdirSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { buildApp, page } from './build.mjs'

if (process.argv.length !== 3) throw new Error('Usage: node examples/check-in/browser.mjs NEW_DIRECTORY')
const dest = resolve(process.argv[2])
const { body, css, ui, runtime, wasm } = buildApp()
const html = page(body, `<link rel="stylesheet" href="./room.css">
  <script type="module" src="./check-in.mjs"></script>`)
const startup = `
await start(async () => {
  const { Blasto } = await import('./blasto.mjs')
  return Blasto.load()
})
`

mkdirSync(dest)
const save = (name, data) => writeFileSync(join(dest, name), data, { flag: 'wx' })
save('blasto.mjs', runtime)
save('program.wasm', wasm)
save('room.css', css)
save('check-in.mjs', ui + startup)
save('index.html', html)
