import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';

const server = spawn(process.execPath, ['playground/server.mjs', '--port', '0'], {
  stdio: ['ignore', 'pipe', 'inherit'],
});
const exit = once(server, 'exit');
const timer = setTimeout(() => server.kill('SIGKILL'), 30000);
try {
  const [line] = await Promise.race([once(server.stdout, 'data'), exit]);
  const base = line.toString().trim();
  const page = await fetch(base);
  assert.equal(page.status, 200);
  assert.match(await page.text(), /Blasto Playground/);
  const { Hello } = await (await fetch(base + '/examples')).json();
  function submit(action, source, headers = {}) {
    return fetch(base + '/api/' + action, {
      method: 'POST', headers: { 'Content-Type': 'application/json', ...headers },
      body: JSON.stringify({ source }),
    });
  }
  for (const [action, expected] of [['check', 'Checked'], ['test', '1 passed'], ['run', 'Hello, Blasto!']]) {
    const response = await submit(action, Hello);
    assert.equal(response.status, 200);
    const result = await response.json();
    assert(result.ok && result.stdout.includes(expected), JSON.stringify(result));
  }
  const stream = await submit('run', Hello, { Accept: 'application/x-ndjson' });
  const events = (await stream.text()).trim().split('\n').map(line => JSON.parse(line));
  assert(events.at(-1).ok);
  assert.equal(events.slice(0, -1).map(event => event.stdout).join('').trim(), 'Hello, Blasto!');
  const bad = await (await submit('check', 'broken')).json();
  assert(!bad.ok && bad.stderr.includes('main.blasto'));
  assert.equal((await submit('check', 'x'.repeat(32769))).status, 413);
  assert.equal((await submit('run', Hello, { Origin: 'https://example.org' })).status, 403);
} finally {
  server.kill();
  const [code] = await exit;
  clearTimeout(timer);
  if (process.platform !== 'win32') assert.equal(code, 0);
}
