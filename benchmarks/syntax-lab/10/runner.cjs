// This runs inside the disposable container. Only the parent sees the expected outputs.
const { readFileSync, writeFileSync } = require('node:fs')
const { spawnSync } = require('node:child_process')

function run(command, args, timeout = 10000) {
  const result = spawnSync(command, args, {
    timeout, killSignal: 'SIGKILL', maxBuffer: 65536, encoding: 'utf8',
    env: { PATH: process.env.PATH, HOME: '/tmp' },
    stdio: ['ignore', 'pipe', 'pipe']
  })
  return {status: result.error ? null : result.status, stdout: result.stdout ?? ''}
}

function measure({source, inputs}) {
  const path = 'program.blasto'
  writeFileSync(path, source, {flag: 'wx'})
  const cli = (action, ...args) => run('blasto', [action, path, ...args])
  const empty = () => ({build: false, tests: null, runs: []})
  const result = {check: false, error: null, signatures: {}, native: empty(), wasi: empty()}
  const check = cli('check', '--json')
  if (check.status !== 0) {
    result.error = check.status === null ? 'check_limit' : JSON.parse(check.stdout).code
    return result
  }
  result.check = true
  const docs = cli('doc', '--json')
  if (docs.status !== 0) throw Error('doc failed for a checked program')
  result.signatures = Object.fromEntries(JSON.parse(docs.stdout).functions.map(f => [f.name, f.signature]))
  for (const [key, target] of [['native', []], ['wasi', ['--target', 'wasm32-wasip1']]]) {
    const program = key === 'native' ? './app' : './app.wasm'
    const record = result[key]
    record.build = cli('build', ...target, '-o', program).status === 0
    if (!record.build) {
      result.error = 'build'
      continue
    }
    const tests = cli('test', ...target, '--json')
    if (tests.status === null || JSON.parse(tests.stdout).code !== 'no_tests') {
      record.tests = tests.status === 0
    }
    record.runs = inputs.map(args => key === 'native'
      ? run(program, args, 3000)
      : run('node', ['--no-warnings', '--disable-wasm-trap-handler', '/wasi.mjs', program, ...args], 3000))
  }
  return result
}

console.log(JSON.stringify(measure(JSON.parse(readFileSync(0, 'utf8')))))
