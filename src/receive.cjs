// Local incident intake, embedded in the CLI. No source access or model calls.
const fs = require('node:fs')
const path = require('node:path')
const http = require('node:http')
const { createHash, randomBytes, timingSafeEqual } = require('node:crypto')
const { parseArgs } = require('node:util')

const LIMIT = 64 * 1024
const events = ['panic', 'repeated_500', 'slow']
const check = ok => { if (!ok) throw Error() }
const fields = (item, keys) => check(item && typeof item === 'object' && !Array.isArray(item) &&
  Object.keys(item).length === keys.length && keys.every(key => Object.hasOwn(item, key)))

// Match the CLI's model adapter. JSON.parse collapses duplicate keys. Count
// object properties that survived and compare to colons outside strings.
function parse(bytes) {
  check(bytes.length <= LIMIT)
  const raw = new TextDecoder('utf-8', { fatal: true }).decode(bytes)
  let count = 0
  const value = JSON.parse(raw, function (_, item) {
    if (!Array.isArray(this)) count++
    return item
  })
  check(raw.replace(/"(?:[^"\\]|\\.)*"/g, '').split(':').length === count)
  return value
}

function mapped(input, allowed) {
  fields(input, ['service', 'handler', 'revision', 'event'])
  check(input.service === allowed.service && input.handler === allowed.handler &&
    input.revision === allowed.revision && events.includes(input.event))
  return input.event
}

function watch(input, allowed) {
  const keys = ['schema', 'handler', 'event']
  check(input.schema === 'blasto.watch.v1' && input.handler === allowed.handler &&
    events.includes(input.event))
  if (input.event === 'slow' && Object.hasOwn(input, 'elapsed_us')) {
    keys.push('elapsed_us', 'budget_ms')
    check(Number.isInteger(input.budget_ms) && input.budget_ms > 0 && input.budget_ms <= 4294967295 &&
      Number.isSafeInteger(input.elapsed_us) && input.elapsed_us >= input.budget_ms * 1000)
  } else if (input.event === 'repeated_500' && Object.hasOwn(input, 'count')) {
    keys.push('count')
    check(input.count === 3)
  }
  fields(input, keys)
  return input.event
}

// Accept only a filtered OTLP/HTTP JSON Logs export. No bodies or raw traces.
function attributes(list, keys) {
  check(Array.isArray(list) && list.length === keys.length)
  const result = Object.create(null)
  for (const item of list) {
    fields(item, ['key', 'value'])
    fields(item.value, ['stringValue'])
    check(keys.includes(item.key) && !Object.hasOwn(result, item.key))
    result[item.key] = item.value.stringValue
  }
  return result
}

function group(list) {
  check(Array.isArray(list) && list.length > 0 && list.length <= 64)
  return list
}

function otlp(input, allowed) {
  fields(input, ['resourceLogs'])
  const accepted = new Set()
  let records = 0
  for (const batch of group(input.resourceLogs)) {
    fields(batch, ['resource', 'scopeLogs'])
    fields(batch.resource, ['attributes'])
    const resource = attributes(batch.resource.attributes, ['service.name'])
    for (const scope of group(batch.scopeLogs)) {
      fields(scope, ['logRecords'])
      for (const record of group(scope.logRecords)) {
        check(++records <= 64)
        fields(record, ['severityNumber', 'attributes'])
        check(Number.isInteger(record.severityNumber) &&
          record.severityNumber >= 17 && record.severityNumber <= 24)
        const a = attributes(record.attributes, ['blasto.handler', 'blasto.event', 'blasto.revision'])
        accepted.add(mapped({ service: resource['service.name'], handler: a['blasto.handler'],
          revision: a['blasto.revision'], event: a['blasto.event'] }, allowed))
      }
    }
  }
  return accepted
}

function queue(directory, allowed) {
  const root = path.resolve(directory)
  try { fs.mkdirSync(root, { mode: 0o700 }) } catch (e) { if (e.code !== 'EEXIST') throw e }
  const initial = fs.lstatSync(root)
  function secure() {
    const dir = fs.lstatSync(root)
    check(dir.isDirectory() && dir.uid === process.geteuid() && (dir.mode & 0o777) === 0o700 &&
      initial.ino === dir.ino && initial.dev === dir.dev)
  }
  secure()
  return event => {
    secure()
    const line = JSON.stringify({ schema: 'blasto.incident.v1', ...allowed, event }) + '\n'
    const file = path.join(root, createHash('sha256').update(line).digest('hex') + '.json')
    function duplicate() {
      const entry = fs.lstatSync(file, { throwIfNoEntry: false })
      if (!entry) return false
      check(entry.isFile() && entry.uid === process.geteuid() && (entry.mode & 0o077) === 0 &&
        entry.size === Buffer.byteLength(line) && fs.readFileSync(file, 'utf8') === line)
      return true
    }
    if (duplicate()) return
    const tmp = path.join(root, '.' + randomBytes(16).toString('hex'))
    // Publish only completed files. Never replace an existing incident or follow a symlink.
    const fd = fs.openSync(tmp, 'wx', 0o600)
    try {
      fs.writeFileSync(fd, line)
      fs.fsyncSync(fd)
      try { fs.linkSync(tmp, file) } catch (e) {
        if (e.code !== 'EEXIST' || !duplicate()) throw e
      }
    } finally {
      fs.closeSync(fd)
      fs.unlinkSync(tmp)
    }
  }
}

async function stream(allowed, save) {
  let pending = Buffer.alloc(0)
  for await (const chunk of process.stdin) {
    pending = Buffer.concat([pending, chunk])
    let end
    while ((end = pending.indexOf(10)) >= 0) {
      save(watch(parse(pending.subarray(0, end)), allowed))
      pending = pending.subarray(end + 1)
    }
    check(pending.length <= LIMIT)
  }
  if (pending.length) save(watch(parse(pending), allowed))
}

function listen(port, allowed, save, token) {
  // Shared across authenticated senders. No map keyed by attacker-controlled data.
  let credit = 30
  let last = performance.now()
  const auth = Buffer.from('Bearer ' + token)
  const server = http.createServer({ maxHeaderSize: 8192, requestTimeout: 10000,
    headersTimeout: 5000, connectionsCheckingInterval: 1000 }, (req, res) => {
    res.shouldKeepAlive = false
    const end = status => {
      res.writeHead(status, { 'Content-Type': 'application/json', Connection: 'close' })
      res.end(status === 200 ? '{}' : '')
    }
    const headers = req.headersDistinct
    const supplied = Buffer.from(headers.authorization?.[0] ?? '')
    if (headers.authorization?.length !== 1 || supplied.length !== auth.length ||
        !timingSafeEqual(supplied, auth)) return end(401)
    const now = performance.now()
    credit = Math.min(30, credit + (now - last) / 1000)
    last = now
    if (credit < 1) return end(429)
    credit--
    if (req.method !== 'POST') return end(405)
    if (!['/v1/logs', '/newrelic', '/datadog'].includes(req.url)) return end(404)
    if (headers['content-type']?.length !== 1 ||
        !/^application\/json(?:;\s*charset=utf-8)?$/i.test(headers['content-type'][0]) ||
        headers['content-encoding']) return end(415)
    if (Number(req.headers['content-length']) > LIMIT) return end(413)
    let size = 0
    const chunks = []
    req.on('error', () => res.destroy())
    req.on('data', chunk => {
      if (res.writableEnded) return
      size += chunk.length
      if (size > LIMIT) return end(413)
      chunks.push(chunk)
    })
    req.on('end', () => {
      if (res.writableEnded) return
      let accepted
      try {
        const input = parse(Buffer.concat(chunks))
        accepted = req.url === '/v1/logs' ? otlp(input, allowed) : [mapped(input, allowed)]
      } catch { return end(400) }
      try { for (const event of accepted) save(event) } catch { return end(503) }
      end(200)
    })
  })
  server.maxConnections = 32
  server.setTimeout(5000)
  server.on('error', () => { console.error('Cannot listen on loopback.'); process.exitCode = 1 })
  server.listen(port, '127.0.0.1', () => {
    console.log('Listening on http://127.0.0.1:' + server.address().port)
  })
}

async function main(args) {
  const text = { type: 'string' }
  const { values: v, tokens } = parseArgs({ args, tokens: true, options: {
    service: text, handler: text, revision: text, queue: text, listen: text, stdin: { type: 'boolean' }
  } })
  check(Number(process.versions.node.split('.')[0]) >= 22)
  check(tokens.length === Object.keys(v).length)
  check(['linux', 'darwin'].includes(process.platform) && v.queue &&
    /^[a-zA-Z0-9][a-zA-Z0-9_.-]{0,63}$/.test(v.service ?? '') &&
    /^[a-zA-Z_]\w{0,63}$/.test(v.handler ?? '') && /^[a-f0-9]{40}$/.test(v.revision ?? ''))
  const allowed = { service: v.service, handler: v.handler, revision: v.revision }
  if (v.stdin) {
    check(v.listen === undefined)
    return stream(allowed, queue(v.queue, allowed))
  }
  const port = v.listen ?? '4318'
  check(/^\d{1,5}$/.test(port) && Number(port) <= 65535)
  const token = process.env.BLASTO_ALERT_TOKEN ?? ''
  if (!/^[a-f0-9]{64}$/.test(token)) {
    console.error('Set BLASTO_ALERT_TOKEN to 32 random bytes encoded as 64 lowercase hex digits.')
    process.exitCode = 1
    return
  }
  listen(Number(port), allowed, queue(v.queue, allowed), token)
}

main(process.argv.slice(require.main === module ? 2 : 1)).catch(() => {
  console.error('Alert intake stopped. Check options, private queue and input format.')
  process.exitCode = 1
})
