// Minimal WASI Preview 1 host. No browser APIs are passed into WebAssembly.
// The build embeds one fixed program in each worker. Never compile message data.
async function run(message) {
  if (Object.keys(message).length !== 2 || !Object.hasOwn(message, "expected") || !Object.hasOwn(message, "argv")) {
    throw new Error("Invalid demo message");
  }
  const { argv, expected } = message;
  const bytes = Uint8Array.from(atob(programBase64), c => c.charCodeAt(0));
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  if (btoa(String.fromCharCode(...new Uint8Array(digest))) !== expected) throw new Error("Unexpected build");
  const module = await WebAssembly.compile(bytes);
  // 64 pages of 64 KiB each. The module cannot grow this memory.
  const ram = new WebAssembly.Memory({ initial: 64, maximum: 64 });
  const memory = () => ram.buffer;
  let remaining = 4096;
  const decoder = new TextDecoder();
  let output = "";
  const exit = new Error("Normal exit");
  const wasi = {
    args_sizes_get(count, size) {
      const view = new DataView(memory());
      view.setUint32(count, argv.length, true);
      view.setUint32(size, argv.reduce((bytes, arg) => bytes + arg.length, 0), true);
      return 0;
    },
    args_get(pointers, buffer) {
      const view = new DataView(memory());
      const bytes = new Uint8Array(view.buffer);
      for (const arg of argv) {
        view.setUint32(pointers, buffer, true);
        bytes.set(arg, buffer);
        pointers += 4;
        buffer += arg.length;
      }
      return 0;
    },
    environ_sizes_get(count, size) {
      const view = new DataView(memory());
      view.setUint32(count, 0, true);
      view.setUint32(size, 0, true);
      return 0;
    },
    environ_get() { return 0; },
    fd_write(fd, vectors, count, written) {
      if (fd !== 1) return 8; // EBADF. Only stdout is available.
      const view = new DataView(memory());
      if (count < 0 || count > 128) throw new Error("Too many output buffers");
      let total = 0;
      for (let i = 0; i < count; i++) {
        const ptr = view.getUint32(vectors + i * 8, true);
        const len = view.getUint32(vectors + i * 8 + 4, true);
        if (len > remaining) throw new Error("Demo output too large");
        remaining -= len;
        output += decoder.decode(new Uint8Array(view.buffer, ptr, len), { stream: true });
        total += len;
      }
      view.setUint32(written, total, true);
      return 0;
    },
    proc_exit(code) {
      if (code === 0) throw exit;
      throw new Error(`Demo exited with status ${code}`);
    },
  };
  const imports = WebAssembly.Module.imports(module);
  const isMemory = i => i.kind === "memory" && i.module === "env" && i.name === "memory";
  const isWasi = i => i.kind === "function" && i.module === "wasi_snapshot_preview1" && Object.hasOwn(wasi, i.name);
  if (imports.filter(isMemory).length !== 1 || imports.some(i => !isMemory(i) && !isWasi(i))) {
    throw new Error("Unsupported demo import");
  }
  const instance = await WebAssembly.instantiate(module, {
    env: { memory: ram },
    wasi_snapshot_preview1: wasi,
  });
  try {
    instance.exports._start();
  } catch (error) {
    if (error !== exit) throw error;
  }
  return output + decoder.decode();
}

globalThis.onmessage = async ({ data }) => {
  try {
    globalThis.postMessage(await run(data));
  } catch {
    globalThis.postMessage(null);
  }
};
