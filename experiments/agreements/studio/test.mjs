// Local test only. The database holds synthetic seats and disappears after the run.
import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { once } from 'node:events'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { DatabaseSync } from 'node:sqlite'
import { fileURLToPath } from 'node:url'
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads'

const source = fileURLToPath(new URL('./tickets.blasto', import.meta.url))
const wasi = fileURLToPath(new URL('../../../tests/wasi.mjs', import.meta.url))

function compile(cli, dir) {
  const options = { cwd: dir, encoding: 'utf8', timeout: 60000 }
  const blasto = (...args) => execFileSync(cli, args, options)
  // The incorrect edit compiles. Keep the original file and its tests intact.
  const original = readFileSync(source, 'utf8')
  const bad = original.replace('noticeAtSale(memberAtSale)', 'noticeAtSale(memberNow)')
  assert.notEqual(bad, original)
  writeFileSync(join(dir, 'mistake.blasto'), bad)
  for (const target of [[], ['--target', 'wasm32-wasip1']]) {
    const report = JSON.parse(blasto('test', source, '--json', ...target))
    assert.equal(report.ok, true)
    assert.ok(report.tests >= 14)
    const wrong = spawnSync(cli, ['test', 'mistake.blasto', '--json', ...target], options)
    assert.equal(wrong.status, 1, wrong.stderr)
    const { failures } = JSON.parse(wrong.stdout)
    for (const [expr, got, want] of [
      ['afterChange(false, true, 180)', '4000', '0'],
      ['afterChange(true, false, 180)', '0', '4000'],
    ]) assert.ok(failures.some(f => f.expr === expr && f.got === got && f.want === want))
  }

  blasto('build', source, '--release', '--emit=worker', '-o', 'worker')
  const routes = JSON.parse(readFileSync(join(dir, 'worker/routes.json'), 'utf8'))
  assert.deepEqual(routes, [{ method: 'GET', path: '/studio', field: 'credit_cents',
    result: 'u32', params: [{ name: 'minutes', max: 4294967295 }] }])
  for (const [minutes, cents] of [['119', '0'], ['120', '4000']]) {
    const result = execFileSync(process.execPath, ['--no-warnings', wasi, 'worker/program.wasm', '0', minutes], options)
    assert.equal(result.trim(), cents)
  }

  const binary = join(dir, process.platform === 'win32' ? 'tickets.exe' : 'tickets')
  blasto('build', source, '--release', '-o', binary)
  return binary
}

// Hold the write lock while reading the seat, deciding and applying the plan.
// The host never looks up current membership or repeats the notice rules.
function cancel(db, binary, seat, minutes, initiator) {
  assert.ok(['student', 'studio'].includes(initiator))
  db.exec('BEGIN IMMEDIATE')
  try {
    const ticket = db.prepare(`SELECT required, paid, open,
      EXISTS(SELECT 1 FROM credits WHERE seat = tickets.id) AS credited
      FROM tickets WHERE id = ?`).get(seat)
    if (!ticket) throw new Error('Unknown seat')
    const args = [minutes, ticket.required, ticket.paid, !!ticket.open, !!ticket.credited, initiator === 'studio']
    const plan = JSON.parse(execFileSync(binary, args.map(String), { encoding: 'utf8', timeout: 5000 }))
    assert.deepEqual(Object.keys(plan).sort(), ['close', 'creditCents'])
    assert.equal(typeof plan.close, 'boolean')
    assert.ok(Number.isInteger(plan.creditCents) && plan.creditCents >= 0 && plan.creditCents <= ticket.paid)
    if (plan.close) {
      const close = db.prepare('UPDATE tickets SET open = 0, cancelled_by = ? WHERE id = ? AND open = 1')
      assert.equal(close.run(initiator, seat).changes, 1)
      // The only payment method in this demo is shop credit, whoever cancelled.
      if (plan.creditCents > 0) db.prepare("INSERT INTO credits VALUES (?, ?, 'studio')").run(seat, plan.creditCents)
    } else {
      assert.equal(plan.creditCents, 0)
    }
    db.exec('COMMIT')
    return plan.creditCents
  } catch (error) {
    db.exec('ROLLBACK')
    throw error
  }
}

function open(path) {
  const db = new DatabaseSync(path)
  db.exec('PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 10000')
  return db
}

async function race(path, binary) {
  const workers = [1, 2].map(() => new Worker(new URL(import.meta.url), { workerData: { path, binary } }))
  try {
    // Both connections must be open before either tries to cancel seat A.
    await Promise.all(workers.map(worker => once(worker, 'message')))
    const results = await Promise.all(workers.map(async worker => {
      const result = once(worker, 'message')
      worker.postMessage('cancel')
      const [cents] = await result
      return cents
    }))
    assert.deepEqual(results.sort((a, b) => a - b), [0, 4000])
  } finally {
    await Promise.all(workers.map(worker => worker.terminate()))
  }
}

async function verify(dir, binary) {
  const path = join(dir, 'studio.db')
  const db = open(path)
  try {
    db.exec(`
      CREATE TABLE tickets (id TEXT PRIMARY KEY, order_id TEXT, required INTEGER NOT NULL, paid INTEGER,
        open INTEGER, cancelled_by TEXT CHECK (cancelled_by IN ('student', 'studio'))) STRICT;
      CREATE TABLE credits (seat TEXT PRIMARY KEY REFERENCES tickets(id), cents INTEGER NOT NULL,
        route TEXT NOT NULL CHECK (route = 'studio')) STRICT;
      -- Import both 0.1 seats with the original promise. No membership lookup.
      CREATE TEMP TABLE old_seats (id TEXT, order_id TEXT, paid INTEGER, open INTEGER) STRICT;
      INSERT INTO old_seats VALUES ('A', 'order1', 4000, 1), ('B', 'order1', 3500, 1);
      INSERT INTO tickets SELECT id, order_id, 120, paid, open, NULL FROM old_seats;
      CREATE TRIGGER fail_write BEFORE INSERT ON credits BEGIN SELECT RAISE(ABORT, 'Ledger unavailable'); END;
    `)
    const seat = id => db.prepare('SELECT open, required, cancelled_by FROM tickets WHERE id = ?').get(id)
    const stillOpen = { open: 1, required: 120, cancelled_by: null }
    // A was bought by a non-member. The proposed 48-hour cutoff must never apply.
    assert.equal(cancel(db, binary, 'A', 119, 'student'), 0)
    assert.deepEqual({ ...seat('A') }, stillOpen)
    assert.throws(() => cancel(db, binary, 'A', 120, 'student'), /Ledger unavailable/)
    assert.deepEqual({ ...seat('A') }, stillOpen)
    assert.equal(db.prepare('SELECT count(*) AS n FROM credits').get().n, 0)
    db.exec('DROP TRIGGER fail_write')
    await race(path, binary)
    assert.equal(seat('A').open, 0)
    assert.deepEqual({ ...seat('B') }, stillOpen)
    assert.equal(cancel(db, binary, 'B', 119, 'student'), 0)
    assert.deepEqual({ ...seat('B') }, stillOpen)
    assert.equal(cancel(db, binary, 'B', 0, 'studio'), 3500)
    assert.equal(seat('B').open, 0)
    assert.equal(cancel(db, binary, 'A', 0, 'studio'), 0)
    const history = db.prepare(`SELECT seat, cents, cancelled_by, route
      FROM credits JOIN tickets ON seat = id ORDER BY seat`).all()
    assert.deepEqual(history.map(row => [row.seat, row.cents, row.cancelled_by, row.route]), [
      ['A', 4000, 'student', 'studio'], ['B', 3500, 'studio', 'studio'],
    ])
    assert.throws(() => db.prepare("INSERT INTO credits VALUES ('B', 3500, 'studio')").run(), /UNIQUE/)
  } finally {
    db.close()
  }
}

if (isMainThread) {
  const cli = resolve(process.argv[2] ?? 'target/release/blasto')
  const dir = mkdtempSync(join(tmpdir(), 'blasto-studio-'))
  try {
    await verify(dir, compile(cli, dir))
    console.log('Studio passed. Native, WASI, Worker module, wrong membership edit, rollback and competing cancellations checked.')
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
} else {
  const db = open(workerData.path)
  parentPort.postMessage('ready')
  await once(parentPort, 'message')
  try {
    const cents = cancel(db, workerData.binary, 'A', 120, 'student')
    db.close()
    parentPort.postMessage(cents)
  } catch (error) {
    db.close()
    throw error
  }
}
