// Run only our trusted sample. Node's WASI runtime is not a security sandbox.
import { readFileSync } from 'node:fs'
import { WASI } from 'node:wasi'

const wasi = new WASI({ version: 'preview1', args: process.argv.slice(2), env: {} })
const bytes = readFileSync(process.argv[2])
const { instance } = await WebAssembly.instantiate(bytes, wasi.getImportObject())
process.exitCode = wasi.start(instance)
