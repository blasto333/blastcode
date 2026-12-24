import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const port = Number(process.argv[2] === '--port' ? process.argv[3] : 4173);
const root = fileURLToPath(new URL('../', import.meta.url));
const targets = resolve(process.env.CARGO_TARGET_DIR || join(root, 'target'));
const windows = process.platform === 'win32';
const binary = process.env.BLASTO_BIN || ['release', 'debug']
  .map(mode => join(targets, mode, windows ? 'blasto.exe' : 'blasto'))
  .find(path => existsSync(path)) || 'blasto';
const read = path => readFileSync(join(root, path), 'utf8');
const html = read('playground/index.html');
const examples = JSON.stringify({
  Hello: read('playground/hello.blasto'),
  'JSON API': read('templates/api/src/main.blasto'),
  Worker: read('templates/worker/src/main.blasto'),
  CLI: read('templates/cli/src/main.blasto'),
  'Data Formatting': read('playground/format.blasto'),
});

const limit = 32 * 1024;
let active;
async function execute(command, source, response, streamOutput) {
  const directory = mkdtempSync(join(tmpdir(), 'blasto-play-'));
  try {
    writeFileSync(join(directory, 'main.blasto'), source);
    const child = spawn(binary, [command, 'main.blasto'], {
      cwd: directory, detached: !windows, stdio: ['ignore', 'pipe', 'pipe'],
      env: { ...process.env, TMPDIR: directory, TMP: directory, TEMP: directory },
    });
    const chunks = { stdout: [], stderr: [] };
    if (streamOutput) {
      response.writeHead(200, { 'Content-Type': 'application/x-ndjson', 'Cache-Control': 'no-store' });
    }
    let bytes = 0;
    let failure;
    function stop(message) {
      if (failure) return;
      failure = message;
      if (!child.pid) return;
      if (windows) {
        spawn('taskkill', ['/pid', String(child.pid), '/T', '/F']);
      } else {
        try { process.kill(-child.pid, 'SIGKILL'); }
        catch (error) { if (error.code !== 'ESRCH') throw error; }
      }
    }
    active = stop;
    const timer = setTimeout(() => stop('Time limit exceeded (10 seconds).'), 10000);
    const disconnect = () => stop('Client disconnected.');
    response.once('close', disconnect);
    for (const stream of Object.keys(chunks)) {
      child[stream].setEncoding('utf8');
      child[stream].on('data', data => {
        bytes += Buffer.byteLength(data);
        if (bytes > 256 * 1024) stop('Output limit exceeded (256 KiB).');
        else if (streamOutput) response.write(JSON.stringify({ [stream]: data }) + '\n');
        else chunks[stream].push(data);
      });
    }
    child.on('error', error => stop(error.message));
    return await new Promise(resolve => child.once('close', code => {
      clearTimeout(timer);
      response.off('close', disconnect);
      resolve({
        ok: !failure && code === 0,
        stdout: chunks.stdout.join(''),
        stderr: chunks.stderr.join('') + (failure || ''),
      });
    }));
  } finally {
    active = undefined;
    rmSync(directory, { recursive: true, force: true, maxRetries: 3 });
  }
}

const server = createServer(async (req, res) => {
  function send(status, value) {
    res.writeHead(status, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
    res.end(typeof value === 'string' ? value : JSON.stringify(value));
  }
  const error = (status, stderr) => send(status, { ok: false, stdout: '', stderr });
  const { host, origin } = req.headers;
  const address = req.socket.localPort;
  if (![`127.0.0.1:${address}`, `localhost:${address}`].includes(host)
      || (origin && origin !== 'http://' + host)) return error(403, 'Local requests only.');
  if (req.method === 'GET' && req.url === '/') {
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'X-Frame-Options': 'DENY' });
    return res.end(html);
  }
  if (req.method === 'GET' && req.url === '/examples') return send(200, examples);
  if (req.method !== 'POST' || !['/api/check', '/api/test', '/api/run'].includes(req.url))
    return error(404, 'Unknown command.');
  if (req.headers['content-type']?.split(';')[0] !== 'application/json')
    return error(415, 'Send JSON with a source field.');
  try {
    const body = [];
    let size = 0;
    for await (const chunk of req) {
      size += chunk.length;
      if (size > limit) return error(413, 'Request exceeds 32 KiB.');
      body.push(chunk);
    }
    const source = JSON.parse(Buffer.concat(body).toString())?.source;
    if (typeof source !== 'string') return error(400, 'Expected source text.');
    if (active) return error(429, 'Another program is running.');
    const streamOutput = req.headers.accept === 'application/x-ndjson';
    const result = await execute(req.url.slice(5), source, res, streamOutput);
    if (streamOutput) res.end(JSON.stringify(result) + '\n');
    else send(200, result);
  } catch (err) {
    if (res.headersSent) return res.destroy();
    if (err instanceof SyntaxError) return error(400, 'Invalid JSON.');
    error(500, err.message);
  }
});
server.listen(port, '127.0.0.1', () => console.log(`http://127.0.0.1:${server.address().port}`));
for (const signal of ['SIGINT', 'SIGTERM']) {
  process.once(signal, () => {
    active?.('Server stopping.');
    server.close();
    server.closeAllConnections();
  });
}
