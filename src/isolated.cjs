// Embedded by the host CLI in a disposable Linux container. Never request
// source bytes until the kernel reports the required isolation settings.
const fs = require('node:fs')
const { spawnSync } = require('node:child_process')
const sdk = '/sdk/bin/blasto'
const source = '/tmp/program.blasto'
const reply = '/tmp/reply.json'
const hidden = '/tmp/hidden.tests'
const sourceLimit = 256 * 1024
const replyLimit = 16 * 1024
const hiddenLimit = 16 * 1024

class Rejected extends Error {}
function check(ok, message) {
  if (!ok) throw new Rejected(message)
}

function read(path) {
  try {
    return fs.readFileSync(path, 'utf8').trim()
  } catch {
    throw new Rejected('cannot verify ' + path)
  }
}

function limits() {
  check(/^0::\//m.test(read('/proc/self/cgroup')), 'cgroup v2 is required')
  const cpu = /^([1-9]\d*)\s+([1-9]\d*)$/.exec(read('/sys/fs/cgroup/cpu.max'))
  check(cpu && BigInt(cpu[1]) <= BigInt(cpu[2]), 'cpu.max must limit the container to one CPU')
  for (const [name, max] of [['pids.max', 128n], ['memory.max', 805306368n]]) {
    const value = read('/sys/fs/cgroup/' + name)
    check(/^[1-9]\d*$/.test(value) && BigInt(value) <= max, name + ' must be at most ' + max)
  }
}

function environment() {
  check(process.getuid() > 0 && process.geteuid() > 0, 'worker must run as a non-root user')
  const status = read('/proc/self/status')
  check(/^NoNewPrivs:[ \t]+1$/m.test(status), 'no-new-privileges is required')
  check(/^CapEff:[ \t]+0+$/m.test(status), 'effective capabilities must be empty')
  const interfaces = read('/proc/net/dev').split('\n').slice(2)
  check(interfaces.length === 1 && /^\s*lo:/.test(interfaces[0]), 'network must be loopback only')
  limits()

  // The per-mount flags, not the underlying superblock flags, describe a
  // read-only bind mount of a writable host filesystem.
  const mounts = read('/proc/self/mountinfo').split('\n').map(line => line.split(' '))
  function flags(path) {
    const rows = mounts.filter(row => row[4] === path)
    check(rows.length === 1 && rows[0][5], 'cannot verify mount ' + path)
    return new Set(rows[0][5].split(','))
  }
  // Older kernels can leave nested mounts writable on a read-only bind.
  const nested = mounts.map(row => row[4]).filter(path => path?.startsWith('/sdk/toolchain/'))
  for (const path of ['/', sdk, '/sdk/toolchain', ...nested]) {
    const options = flags(path)
    check(options.has('ro') && !options.has('rw'), path + ' must be read-only')
  }
  const tmp = flags('/tmp')
  check(tmp.has('rw') && !tmp.has('ro') && !tmp.has('noexec'), '/tmp must allow writes and execution')
  const stat = fs.statfsSync('/tmp', { bigint: true })
  check(stat.type === 0x01021994n && stat.blocks > 0n && stat.bsize > 0n &&
    stat.blocks * stat.bsize <= 256n * 1024n * 1024n, '/tmp must be a tmpfs of at most 256 MiB')
  fs.accessSync('/tmp', fs.constants.W_OK | fs.constants.X_OK)
  fs.accessSync(sdk, fs.constants.X_OK)
  fs.accessSync('/sdk/toolchain/bin/rustc', fs.constants.X_OK)
}

function validate([command, path, ...args]) {
  const invalid = 'invalid isolated command'
  check(['test', 'fix', 'generate', 'replay'].includes(command) && path === source, invalid)
  const needsReply = command === 'fix' || command === 'generate'
  const allowed = new Set(command === 'test'
    ? ['--json', '--release', '--target', '--coverage'] : ['--json', '--function', '--reply'])
  if (needsReply) allowed.add('--hidden-tests')
  for (let i = 0; i < args.length; i++) {
    const flag = args[i]
    check(allowed.delete(flag), invalid)
    if (flag === '--target') check(args[++i] === 'wasm32-wasip1', invalid)
    if (flag === '--reply') check(args[++i] === reply, invalid)
    if (flag === '--hidden-tests') check(args[++i] === hidden, invalid)
    if (flag === '--function') check(/^[A-Za-z_]\w*$/.test(args[++i] ?? ''), invalid)
  }
  const withReply = args.includes('--reply')
  if (needsReply) check(withReply, 'isolated verification requires a saved reply')
  if (command === 'generate') check(!allowed.has('--function'), 'isolated generation requires a function')
  if (command === 'replay') check(!allowed.has('--function'), 'isolated replay requires a function')
  return { withReply, withHidden: args.includes('--hidden-tests') }
}

async function receive({ withReply, withHidden }) {
  const bytes = Buffer.alloc(8 + sourceLimit + (withReply ? replyLimit : 0) + (withHidden ? hiddenLimit : 0))
  let used = 0
  for await (const chunk of process.stdin) {
    check(used + chunk.length <= bytes.length, 'isolated input exceeds size limit')
    bytes.set(chunk, used)
    used += chunk.length
  }
  // Two little-endian byte counts delimit the program and saved reply.
  // Only an explicit --hidden-tests permits any bytes after the reply.
  check(used >= 8, 'missing isolated input header')
  const sourceSize = bytes.readUInt32LE(0)
  const replySize = bytes.readUInt32LE(4)
  const sourceEnd = 8 + sourceSize
  const replyEnd = sourceEnd + replySize
  check(sourceSize <= sourceLimit && sourceEnd <= used, 'invalid source length')
  check(replyEnd <= used && replySize <= replyLimit && (replySize > 0) === withReply, 'invalid reply length')
  check(used - replyEnd <= hiddenLimit && (used > replyEnd) === withHidden, 'invalid hidden tests length')
  const options = { flag: 'wx', mode: 0o600 }
  fs.writeFileSync(source, bytes.subarray(8, sourceEnd), options)
  if (withReply) fs.writeFileSync(reply, bytes.subarray(sourceEnd, replyEnd), options)
  if (withHidden) fs.writeFileSync(hidden, bytes.subarray(replyEnd, used), options)
}

async function main() {
  const args = process.argv.slice(1)
  const inputs = validate(args)
  environment()
  process.stdout.write('READY\n')
  await receive(inputs)
  const result = spawnSync(sdk, args, {
    cwd: '/tmp', env: { PATH: '/usr/local/bin:/usr/bin:/bin', HOME: '/tmp' },
    stdio: ['ignore', 'pipe', 'pipe'], timeout: 80000, killSignal: 'SIGKILL', maxBuffer: 1024 * 1024
  })
  check(result.error?.code !== 'ETIMEDOUT', 'isolated verification timed out')
  check(result.error?.code !== 'ENOBUFS', 'isolated output exceeds 1 MiB')
  check(!result.error && !result.signal && [0, 1].includes(result.status), 'isolated SDK failed')
  process.stdout.write(result.stdout)
  process.stderr.write(result.stderr)
  process.exitCode = result.status
}

main().catch(error => {
  const reason = error instanceof Rejected ? error.message : 'cannot prepare isolated SDK or scratch files'
  process.stderr.write(reason + '\n')
  process.exitCode = 125
})
