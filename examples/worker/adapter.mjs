import routes from './build/routes.mjs'

// Implement only the Preview 1 imports used by this trusted example. Give each
// invocation fresh memory, argv and stdout. Never compile code from a request.
function invoke(module, values) {
  const args = ['blasto', ...values].map(s => new TextEncoder().encode(s + '\0'))
  const decoder = new TextDecoder('utf-8', { fatal: true })
  let output = ''
  const exit = new Error('normal exit')
  const memory = () => new DataView(instance.exports.memory.buffer)
  const instance = new WebAssembly.Instance(module, {
    wasi_snapshot_preview1: {
      args_sizes_get(count, size) {
        memory().setUint32(count, args.length, true)
        memory().setUint32(size, args.reduce((n, s) => n + s.length, 0), true)
        return 0
      },
      args_get(argv, offset) {
        const view = memory()
        for (const arg of args) {
          view.setUint32(argv, offset, true)
          new Uint8Array(view.buffer, offset, arg.length).set(arg)
          argv += 4
          offset += arg.length
        }
        return 0
      },
      environ_sizes_get(count, size) {
        memory().setUint32(count, 0, true)
        memory().setUint32(size, 0, true)
        return 0
      },
      environ_get() { return 0 },
      fd_write(fd, vectors, count, written) {
        if (fd !== 1) return 8 // EBADF
        const view = memory()
        let total = 0
        for (let i = 0; i < count; i++) {
          const ptr = view.getUint32(vectors + 8 * i, true)
          const size = view.getUint32(vectors + 8 * i + 4, true)
          output += decoder.decode(new Uint8Array(view.buffer, ptr, size), { stream: true })
          total += size
        }
        view.setUint32(written, total, true)
        return 0
      },
      proc_exit(code) {
        if (code === 0) throw exit
        throw new Error('WASI command failed')
      },
    },
  })
  try {
    instance.exports._start()
  } catch (error) {
    if (error !== exit) throw error
  }
  output += decoder.decode()
  if (!output.endsWith('\n')) throw new Error('Missing output')
  return output.slice(0, -1)
}

// Match the native server's raw ASCII decimal query format. URLSearchParams
// would decode percent escapes that the native server rejects.
function argumentsFor(query, params) {
  const fields = new Map()
  for (const pair of query ? query.split('&') : []) {
    const match = /^([A-Za-z_]\w*)=([0-9]+)$/.exec(pair)
    if (!match || fields.has(match[1])) return null
    fields.set(match[1], Number(match[2]))
  }
  if (fields.size !== params.length) return null
  const values = []
  for (const { name, max } of params) {
    if (!fields.has(name) || fields.get(name) > max) return null
    values.push(String(fields.get(name)))
  }
  return values
}

function json(status, value) {
  const headers = { 'Cache-Control': 'no-store', 'X-Content-Type-Options': 'nosniff' }
  if (status === 405) headers.Allow = 'GET'
  return Response.json(value, { status, headers })
}

export function handle(request, modules) {
  if (request.method !== 'GET') return json(405, { error: 'method_not_allowed' })
  const { pathname, search } = new URL(request.url)
  if (request.body || !/^\/(?:[\w-]+(?:\/[\w-]+)*)?$/.test(pathname)) {
    return json(400, { error: 'invalid_request' })
  }
  const index = routes.findIndex(route => route.path === pathname)
  if (index === -1) return json(404, { error: 'not_found' })
  const { params, field, result } = routes[index]
  const args = argumentsFor(search.slice(1), params)
  if (!args) return json(400, { error: 'invalid_request' })
  try {
    const value = invoke(modules[index], args)
    if (result !== 'str' && !/^[0-9]+$/.test(value)) throw new Error('Invalid result')
    return json(200, { [field]: result === 'str' ? value : Number(value) })
  } catch {
    return json(500, { error: 'calculation_failed' })
  }
}
