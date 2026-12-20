import { writeFileSync } from 'node:fs'
import { buildApp, page } from './build.mjs'

if (process.argv.length !== 3 || !process.argv[2].endsWith('.html')) {
  throw new Error('Usage: node examples/check-in/offline.mjs NEW_FILE.html')
}
const { body, css, ui, runtime, wasm } = buildApp()
const startup = `
await start(() => {
  const bytes = Uint8Array.from(atob('${wasm.toString('base64')}'), x => x.charCodeAt(0))
  return Blasto.load(new WebAssembly.Module(bytes))
})
`
const js = runtime + '\n' + ui + startup
if (/<\/script/i.test(js) || /<\/style/i.test(css)) throw new Error('Unexpected embedded markup')
const html = page(body, `<style>${css}</style>
  <script type="module">${js}</script>`)
writeFileSync(process.argv[2], html, { flag: 'wx' })
