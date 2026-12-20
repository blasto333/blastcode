// Exercise the embedded worker with synthetic procfs, cgroups, pipes and SDK.
// No Docker daemon, executable input or filesystem writes are involved.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { Script } from 'node:vm'

const worker = new Script(readFileSync(new URL('../src/isolated.cjs', import.meta.url), 'utf8'))
const program = '/tmp/program.blasto'
const reply = '/tmp/reply.json'
const hidden = '/tmp/hidden.tests'
const sdk = '/sdk/bin/blasto'
const test = ['test', program, '--json']
const fix = ['fix', program, '--reply', reply, '--json']
const generate = ['generate', program, '--function', 'quote', '--reply', reply, '--json']
const replay = ['replay', program, '--function', 'quote']
const verifyReplay = [...replay, '--reply', reply]
const withHidden = ['--hidden-tests', hidden]
const source = Buffer.from('function main(): void { console.log("π"); }\n')
const patch = Buffer.from('{"replace":"1"}\n')
const cases = Buffer.from('test(quote(1, 1) === 1);\n')
const mounts = `10 9 0:23 / / ro,relatime - overlay overlay rw
11 10 8:1 /sdk/bin/blasto /sdk/bin/blasto ro,relatime - ext4 /dev/sda1 rw
12 10 8:1 /sdk/toolchain /sdk/toolchain ro,relatime - ext4 /dev/sda1 rw
13 10 0:30 / /tmp rw,nosuid,nodev,relatime - tmpfs tmpfs rw,size=262144k`
const kernel = {
  '/proc/self/status': 'Name:\tnode\nCapEff:\t0000000000000000\nNoNewPrivs:\t1\n',
  '/proc/net/dev': 'Inter-| Receive | Transmit\n face |bytes\n    lo: 0 0 0 0\n',
  '/proc/self/cgroup': '0::/\n',
  '/proc/self/mountinfo': mounts,
  '/sys/fs/cgroup/cpu.max': '100000 100000\n',
  '/sys/fs/cgroup/memory.max': '805306368\n',
  '/sys/fs/cgroup/pids.max': '128\n'
}
const tmpfs = { type: 0x01021994n, bsize: 4096n, blocks: 65536n }
const ready = Buffer.from('READY\n')
const cli = { status: 0, stdout: Buffer.from('{"ok":true}\n'), stderr: Buffer.alloc(0) }

function frame(data, proposal = Buffer.alloc(0), tests = Buffer.alloc(0)) {
  const header = Buffer.alloc(8)
  header.writeUInt32LE(data.length, 0)
  header.writeUInt32LE(proposal.length, 4)
  return Buffer.concat([header, data, proposal, tests])
}

async function run({ args = test, files = {}, stat = {}, uid = 65532, euid = 65532,
  input = frame(source), result = cli, failAccess, failWrite, failure } = {}) {
  const stdout = [], stderr = [], writes = [], calls = []
  const process = {
    argv: ['node', ...args], env: { PRIVATE: 'never inherit' },
    getuid: () => uid, geteuid: () => euid,
    stdout: { write: data => stdout.push(Buffer.from(data)) },
    stderr: { write: data => stderr.push(Buffer.from(data)) }
  }
  let beforeRead
  process.stdin = (async function * () {
    beforeRead = Buffer.concat(stdout)
    yield input.subarray(0, 2)
    yield input.subarray(2, 7)
    yield input.subarray(7)
  })()
  const fs = {
    constants: { W_OK: 2, X_OK: 1 },
    readFileSync(path) {
      const value = { ...kernel, ...files }[path]
      if (value === undefined) throw Error('PRIVATE')
      return value
    },
    statfsSync(path, options) {
      assert.equal(path, '/tmp')
      assert.equal(options.bigint, true)
      return { ...tmpfs, ...stat }
    },
    accessSync(path) { if (path === failAccess) throw Error('PRIVATE') },
    writeFileSync(path, data, options) {
      if (failWrite) throw Error('PRIVATE')
      writes.push([path, Buffer.from(data), { ...options }])
    }
  }
  function spawnSync(path, args, options) {
    calls.push([path, Array.from(args), structuredClone(options)])
    return result
  }
  const modules = { 'node:fs': fs, 'node:child_process': { spawnSync } }
  await worker.runInNewContext({ Buffer, process, require: name => modules[name] })
  const out = Buffer.concat(stdout)
  const err = Buffer.concat(stderr)
  if (failure) {
    assert.equal(process.exitCode, 125)
    assert.deepEqual(out, failure === 'preflight' ? Buffer.alloc(0) : ready)
    assert.match(err.toString(), /^[^\n]{1,100}\n$/)
    assert.doesNotMatch(err.toString(), /PRIVATE/)
    if (failure === 'preflight') assert.equal(beforeRead, undefined)
    if (failure !== 'sdk') {
      assert.equal(calls.length, 0)
      assert.equal(writes.length, 0)
    }
    return
  }
  assert.deepEqual(beforeRead, ready)
  assert.equal(process.exitCode, result.status)
  assert.deepEqual(out, Buffer.concat([ready, result.stdout]))
  assert.deepEqual(err, result.stderr)
  const end = 8 + input.readUInt32LE(0)
  const replyEnd = end + input.readUInt32LE(4)
  const options = { flag: 'wx', mode: 0o600 }
  const expected = [[program, input.subarray(8, end), options]]
  if (args.includes('--reply')) expected.push([reply, input.subarray(end, replyEnd), options])
  if (args.includes('--hidden-tests')) expected.push([hidden, input.subarray(replyEnd), options])
  assert.deepEqual(writes, expected)
  assert.deepEqual(calls, [[sdk, args, {
    cwd: '/tmp', env: { PATH: '/usr/local/bin:/usr/bin:/bin', HOME: '/tmp' },
    stdio: ['ignore', 'pipe', 'pipe'], timeout: 80000, killSignal: 'SIGKILL', maxBuffer: 1048576
  }]])
}

await run()
await run({ args: [...test, '--coverage', '--release', '--target', 'wasm32-wasip1'],
  files: { '/proc/self/cgroup': '0::/child', '/sys/fs/cgroup/cpu.max': '25000 100000' },
  result: { status: 1, stdout: Buffer.from('failed\n'), stderr: Buffer.from([0, 255, 10]) } })
await run({ args: fix, input: frame(source, patch) })
await run({ args: generate, input: frame(source, patch) })
for (const flags of [[], ['--json']]) {
  await run({ args: [...replay, ...flags] })
  await run({ args: [...verifyReplay, ...flags], input: frame(source, patch) })
}
for (const command of [fix, generate]) {
  await run({ args: [...command, ...withHidden], input: frame(source, patch, cases) })
}
await run({ args: [...fix, '--function', 'total'],
  input: frame(Buffer.alloc(256 * 1024), Buffer.alloc(16 * 1024)) })
await run({ args: [...generate, ...withHidden],
  input: frame(Buffer.alloc(256 * 1024), Buffer.alloc(16 * 1024, 1), Buffer.alloc(16 * 1024, 2)) })

for (const args of [
  ['run', program], ['test', '/other.blasto'], ['fix', program], ['fix', program, '--reply', '/other'],
  [...test, '--json'], [...test, '--reply', reply], [...test, '--target', 'other'],
  [...test, '--coverage', '--coverage'], [...fix, '--coverage'], [...generate, '--coverage'],
  [...fix, '--function'], [...fix, '--function', 'x/y'], [...fix, '--apply'], [...fix, '--model', 'x'],
  ['generate', program, '--reply', reply], ['generate', program, '--function', 'quote'],
  ['generate', program, '--function', '3x', '--reply', reply], [...generate, '--function', 'other'],
  [...generate, '--apply'], [...generate, '--model', 'x'], [...generate, '--target', 'wasm32-wasip1'],
  ['replay', program], ['replay', program, '--reply', reply], ['replay', program, '--function', 'cart.quote'],
  [...replay, '--function', 'other'], [...replay, '--reply', '/other'], [...verifyReplay, '--reply', reply],
  [...replay, ...withHidden], [...verifyReplay, ...withHidden], [...replay, '--model', 'x'],
  [...replay, '--remote', 'openai'], [...replay, '--apply'], [...replay, '--target', 'wasm32-wasip1'],
  [...test, ...withHidden], [...fix, '--hidden-tests'], [...generate, '--hidden-tests', '/other'],
  [...fix, ...withHidden, ...withHidden]
]) await run({ args, failure: 'preflight' })

for (const [path, ...values] of [
  ['/proc/self/status', 'NoNewPrivs: 0\nCapEff: 0000', 'NoNewPrivs: 1\nCapEff: 0001', ''],
  ['/proc/net/dev', '', kernel['/proc/net/dev'] + ' eth0: 0 0 0\n'],
  ['/proc/self/cgroup', '5:cpu:/'],
  ['/sys/fs/cgroup/cpu.max', undefined, 'max 100000', '100001 100000', '0 100000', '1 0'],
  ['/sys/fs/cgroup/pids.max', undefined, 'max', '129', '12x'],
  ['/sys/fs/cgroup/memory.max', undefined, 'max', '805306369', '0'],
  ['/proc/self/mountinfo', mounts.replace(' / ro,', ' / rw,'), mounts.replace(sdk + ' ro', sdk + ' rw'),
    mounts + '\n14 12 8:1 /lib /sdk/toolchain/lib rw,relatime - ext4 /dev/sda1 rw',
    mounts.replace('/sdk/toolchain ro', '/sdk/toolchain rw'), mounts.replace('/tmp rw', '/tmp rw,noexec'),
    mounts.replace('/tmp rw', '/tmp ro'), mounts.replace('/sdk/bin/blasto ro', '/elsewhere ro')]
]) {
  for (const value of values) await run({ files: { [path]: value }, failure: 'preflight' })
}
for (const invalid of [{ uid: 0 }, { euid: 0 }, { stat: { type: 1n } }, { stat: { blocks: 0n } },
  { stat: { blocks: 65537n } }, { failAccess: sdk }]) await run({ ...invalid, failure: 'preflight' })

for (const command of [test, replay]) {
  for (const input of [Buffer.alloc(7), frame(source).subarray(0, -1), frame(source, patch),
    frame(source, undefined, cases), frame(Buffer.alloc(256 * 1024 + 1))]) {
    await run({ args: command, input, failure: 'input' })
  }
}
for (const command of [fix, generate, verifyReplay]) {
  for (const input of [frame(source), frame(source, patch).subarray(0, -1), frame(source, patch, cases),
    frame(source, Buffer.alloc(16385)), frame(Buffer.alloc(256 * 1024 + 1), patch)]) {
    await run({ args: command, input, failure: 'input' })
  }
}
for (const command of [fix, generate]) {
  for (const input of [frame(source, undefined, cases), frame(source, patch),
    frame(source, patch, Buffer.alloc(16385)), frame(source, Buffer.alloc(16385), cases)]) {
    await run({ args: [...command, ...withHidden], input, failure: 'input' })
  }
}
await run({ failWrite: true, failure: 'input' })
for (const result of [{ error: { code: 'ETIMEDOUT' } }, { error: { code: 'ENOBUFS' } },
  { status: 2 }, { signal: 'SIGKILL' }]) await run({ result: { ...cli, ...result }, failure: 'sdk' })
console.log('Isolated worker checks passed with synthetic container and SDK fixtures.')
