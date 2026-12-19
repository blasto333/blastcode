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
  if (!reply || typeof reply !== 'object' ||
      Object.keys(reply).sort().join(',') !== 'id,replace,rev' ||
      !['id', 'replace', 'rev'].every(k => typeof reply[k] === 'string' && reply[k].isWellFormed())) process.exit(2)
  // JSON.parse keeps only the last repeated key. This flat format must have
  // exactly three key strings and three value strings in the original JSON.
  if (raw.match(/"(?:[^"\\]|\\.)*"/g).length !== 6) process.exit(2)
  if (reply.id !== id) process.exit(3)
  if (reply.rev !== revision) process.exit(4)
  process.stdout.write(revision + '\n' + reply.replace)
} else {
  process.stdout.write(revision + '\n')
}
