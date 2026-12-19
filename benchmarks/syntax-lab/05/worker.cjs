// Only the host scorer chooses commands. No answer, test or input is shell code.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const { spawnSync } = require('node:child_process')
const { createInterface } = require('node:readline')

function verify() {
  const read = path => fs.readFileSync(path, 'utf8')
  assert.equal(process.geteuid(), 1000)
  const status = read('/proc/self/status')
  assert.match(status, /^NoNewPrivs:\s+1$/m)
  assert.match(status, /^CapEff:\s+0+$/m)
  assert.match(status, /^Seccomp:\s+2$/m)
  const network = read('/proc/net/dev').trim().split('\n').slice(2)
  assert.equal(network.length, 1)
  assert.match(network[0], /^\s*lo:/)
  const mounts = read('/proc/self/mountinfo').trim().split('\n').map(line => line.split(' '))
  for (const path of ['/', '/usr', '/lib64', '/lib/x86_64-linux-gnu', '/toolchain',
                      '/node', '/blasto', '/worker.cjs', '/wasi.mjs']) {
    const mount = mounts.filter(row => row[4] === path)
    assert.equal(mount.length, 1)
    assert(mount[0][5].split(',').includes('ro'))
  }
  const tmp = fs.statfsSync('/tmp')
  assert.equal(tmp.type, 0x01021994)
  assert(tmp.blocks > 0 && tmp.blocks * tmp.bsize <= 256 * 1024 * 1024)
  const limits = read('/proc/self/limits')
  for (const [name, n] of [['cpu time', 15], ['processes', 128], ['file size', 33554432],
                           ['address space', 2147483648], ['open files', 128]]) {
    assert.match(limits, new RegExp('^Max ' + name + '\\s+' + n + '\\s+' + n + '\\s', 'm'))
  }
}

function execute([command, ...args]) {
  if (command === 'blasto') {
    assert(['check', 'doc', 'build', 'test'].includes(args[0]))
    assert.equal(args[1], 'main.blasto')
  } else if (command === 'node') {
    assert.deepEqual(args.slice(0, 3), ['--no-warnings', '/wasi.mjs', 'program.wasm'])
  } else {
    assert.equal(command, './program')
  }
  const result = spawnSync(command, args, {
    cwd: '/tmp',
    env: { PATH: '/:/toolchain/bin:/usr/bin:/bin', HOME: '/tmp',
           NODE_OPTIONS: '--disable-wasm-trap-handler' },
    stdio: ['ignore', 'pipe', 'pipe'], timeout: 20000, killSignal: 'SIGKILL',
    maxBuffer: 1024 * 1024
  })
  if (result.error) {
    assert(['ETIMEDOUT', 'ENOBUFS'].includes(result.error.code))
    return { status: result.error.code === 'ETIMEDOUT' ? 124 : 125, stdout: '', stderr: '' }
  }
  return { status: result.status ?? 125, stdout: result.stdout.toString('base64'),
           stderr: result.stderr.toString('base64') }
}

async function main() {
  verify()
  const input = createInterface({ input: process.stdin })
  console.log(JSON.stringify('ready'))
  let received = false
  for await (const line of input) {
    const data = JSON.parse(line)
    if (!received) {
      assert(typeof data === 'string' && Buffer.byteLength(data) <= 256 * 1024)
      fs.writeFileSync('main.blasto', data, { flag: 'wx', mode: 0o600 })
      received = true
    } else {
      console.log(JSON.stringify(execute(data)))
    }
  }
}

main().catch(error => {
  console.error('Offline worker failed:', error.message)
  process.exit(125)
})
