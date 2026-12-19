// Compile one WASI command per @GET annotation in the trusted, checked-in sample.
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = fileURLToPath(new URL('.', import.meta.url))
const cli = resolve(here, '../../target/release', process.platform === 'win32' ? 'blasto.exe' : 'blasto')
const source = resolve(here, '../web.blasto')
const text = readFileSync(source, 'utf8').split(/\r?\n/)
const { functions } = JSON.parse(execFileSync(cli, ['doc', source, '--json']))
const main = functions.at(-1)
if (main.name !== 'main' || !/^fn main\(\)\s*\{[^{}]*\}\s*$/.test(text.slice(main.line - 1).join('\n'))) {
  throw new Error('Expected the final simple main() in examples/web.blasto')
}
const helpers = text.slice(0, main.line - 1).join('\n')
const routes = functions.filter(fn => fn.route)
const build = join(here, 'build')
mkdirSync(build, { recursive: true })
const temp = mkdtempSync(join(build, 'compile-'))
try {
  for (const [i, { name, signature, route }] of routes.entries()) {
    // Route bounds can narrow an integer. Read its declared type from the signature.
    const args = route.params.map(p => p.name)
    const types = signature.match(/\b(?:u8|u16|u32)\b(?=[,)])/g) ?? []
    if (types.length !== args.length || ![name, ...args].every(s => /^[a-zA-Z_]\w*$/.test(s))) {
      throw new Error('Unsupported GET signature: ' + signature)
    }
    const params = args.map((arg, j) => arg + ': ' + types[j]).join(', ')
    const entry = 'fn main(' + params + ') { print(' + name + '(' + args.join(', ') + ')) }'
    const file = join(temp, i + '.blasto')
    writeFileSync(file, helpers + '\n' + entry + '\n')
    execFileSync(cli, ['build', file, '--target', 'wasm32-wasip1', '--release',
      '-o', join(build, i + '.wasm')], { stdio: 'inherit' })
  }
} finally {
  rmSync(temp, { recursive: true })
}
const names = routes.map((_, i) => 'wasm' + i)
const imports = names.map((name, i) => "import " + name + " from './" + i + ".wasm'")
writeFileSync(join(build, 'modules.mjs'), imports.join('\n') + '\nexport default [' + names.join(', ') + ']\n')
writeFileSync(join(build, 'routes.mjs'), 'export default ' + JSON.stringify(routes.map(fn => fn.route)) + '\n')
