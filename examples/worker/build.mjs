// Build the same output as the CLI without overwriting a previous user's files.
import { execFileSync } from 'node:child_process'
import { constants, copyFileSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = fileURLToPath(new URL('.', import.meta.url))
const cli = resolve(here, '../../target/release', process.platform === 'win32' ? 'blasto.exe' : 'blasto')
const build = join(here, 'build')
const temp = mkdtempSync(join(tmpdir(), 'blasto-worker-'))
try {
  const output = join(temp, 'worker')
  execFileSync(cli, ['build', resolve(here, '../web.blasto'), '--release', '--emit=worker', '-o', output])
  mkdirSync(build, { recursive: true })
  if (!lstatSync(build).isDirectory()) throw new Error('Expected a local build directory')
  const files = ['worker.mjs', 'program.wasm', 'routes.json', 'wrangler.jsonc']
  const missing = files.filter(name => {
    const dest = join(build, name)
    const stat = lstatSync(dest, { throwIfNoEntry: false })
    if (!stat) return true
    if (!stat.isFile() || !readFileSync(dest).equals(readFileSync(join(output, name)))) {
      throw new Error('Move examples/worker/build aside before rebuilding. File differs: ' + name)
    }
    return false
  })
  for (const name of missing) copyFileSync(join(output, name), join(build, name), constants.COPYFILE_EXCL)
  console.log('Worker ready in examples/worker/build/')
} finally {
  rmSync(temp, { recursive: true, force: true })
}
