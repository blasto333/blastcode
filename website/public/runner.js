// Minimal WASI Preview 1 host for the three precompiled, trusted examples.
export async function runDemo(slug, args = []) {
  if (!["hello", "gate", "cart"].includes(slug)) throw new Error("Unknown demo");
  if (args.some(arg => arg.includes("\0"))) throw new Error("Invalid argument");

  const response = await fetch(new URL(`./demos/${slug}.wasm`, import.meta.url));
  if (!response.ok) throw new Error(`Demo download failed (${response.status})`);

  // WASI includes the program name and stores each UTF-8 string with a trailing NUL.
  const encoder = new TextEncoder();
  const argv = [slug, ...args].map(arg => encoder.encode(arg + "\0"));
  const decoder = new TextDecoder();
  let output = "";
  const exit = new Error("Normal exit");
  const memory = () => instance.exports.memory.buffer;
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {
    wasi_snapshot_preview1: {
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
        let total = 0;
        for (let i = 0; i < count; i++) {
          const ptr = view.getUint32(vectors + i * 8, true);
          const len = view.getUint32(vectors + i * 8 + 4, true);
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
    },
  });
  try {
    instance.exports._start();
  } catch (error) {
    if (error !== exit) throw error;
  }
  return output + decoder.decode();
}
