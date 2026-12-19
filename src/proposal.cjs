// Node is already required for WASI replay. Use its standard JSON parser and
// SHA-256 implementation. Source and reply are data, never JavaScript code.
const { readFileSync } = require('node:fs')
const { createHash } = require('node:crypto')
const [length, id, mode] = process.argv.slice(1)
const bytes = readFileSync(0)
const revision = createHash('sha256').update(bytes.subarray(0, Number(length))).digest('hex')
if (mode === 'verify') {
  const raw = bytes.subarray(Number(length)).toString('utf8')
  let reply
  try {
    reply = JSON.parse(raw)
  } catch {
    process.exit(2)
  }
  const suggest = id.endsWith('.inputs')
  const string = s => typeof s === 'string' && s.isWellFormed()
  if (!reply || typeof reply !== 'object' || Object.keys(reply).length !== 3 ||
      !string(reply.id) || !string(reply.rev)) process.exit(2)
  if (suggest) {
    if (!Array.isArray(reply.inputs) || reply.inputs.length < 1 || reply.inputs.length > 4 ||
        !reply.inputs.every(s => string(s) && s.trim() && !/[\r\n]/.test(s))) process.exit(2)
  } else if (!string(reply.replace)) process.exit(2)
  // Both reply formats have exactly three keys. Ignore separators inside
  // strings and reject duplicate keys that JSON.parse would silently merge.
  if (raw.replace(/"(?:[^"\\]|\\.)*"/g, '').split(':').length !== 4) process.exit(2)
  if (reply.id !== id) process.exit(3)
  if (reply.rev !== revision) process.exit(4)
  process.stdout.write(revision + '\n' + (suggest ? reply.inputs.join('\n') : reply.replace))
} else {
  process.stdout.write(revision + '\n')
}
