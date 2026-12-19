// Packaged by box.py. Keep this worker inside the disposable container.
const { spawnSync } = require('node:child_process')
const fs = require('node:fs')
if (process.cwd() !== '/tmp' || process.getuid() !== 65532 || !fs.existsSync('/.dockerenv')) {
  throw Error('Use box.py run')
}
const { source, args } = JSON.parse(fs.readFileSync(0, 'utf8'))
const outputs = args.map(() => [null, null])
const errors = []
const result = { parse: null, check: false, edits: [], native: false, wasi: false, outputs, errors }

function invoke(label, [file, ...argv], build) {
  const run = spawnSync(file, argv, {
    stdio: ['ignore', 'pipe', 'pipe'], timeout: build ? 20000 : 3000,
    maxBuffer: 65536, killSignal: 'SIGKILL'
  })
  if (run.error || (run.status !== 0 && !(label === 'check' && run.status === 1)) || run.stderr.length) {
    const detail = run.error || run.stderr.toString().slice(0, 1024) || run.signal || run.status
    errors.push(label + ': ' + detail)
    return null
  }
  if (label === 'check') {
    const report = JSON.parse(run.stdout)
    if (report.ok !== (run.status === 0)) throw Error('inconsistent check result')
    if (!report.ok) errors.push('check: ' + report.code + ': ' + report.message)
    result.parse = report.ok || report.code === 'compile' ? true : report.code === 'parse' ? false : null
    result.edits = report.edits || []
    return report.ok
  }
  if (!require('node:buffer').isUtf8(run.stdout)) {
    errors.push(label + ': invalid UTF-8')
    return null
  }
  return run.stdout.toString()
}

fs.writeFileSync('input.blasto', source)
result.check = invoke('check', ['blasto', 'check', 'input.blasto', '--json', '--suggest'], true) === true
if (result.check) {
  for (const [i, target] of ['native', 'wasi'].entries()) {
    const artifact = i ? './out.wasm' : './out'
    const flags = i ? ['--target', 'wasm32-wasip1'] : []
    const runner = i ? ['node', '--no-warnings', '--disable-wasm-trap-handler',
      '--max-old-space-size=128', '--wasm-max-mem-pages=2048', '/wasi.mjs'] : []
    result[target] = invoke(target, ['blasto', 'build', 'input.blasto', ...flags, '-o', artifact], true) !== null
    if (result[target]) {
      args.forEach((input, j) => {
        outputs[j][i] = invoke(target + ' ' + j, [...runner, artifact, ...input], false)
      })
    }
  }
}
console.log(JSON.stringify(result))
