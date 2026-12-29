/** Run the site's small WASI command with only in-memory stdin and stdout. */
function run(module: WebAssembly.Module, input: Uint8Array): string {
  let offset = 0;
  let output = '';
  const decoder = new TextDecoder('utf-8', { fatal: true });

  // WASI preview 1 passes arrays of little-endian (address, length) pairs.
  // Obtain the current buffer on every call because Rust can grow its memory.
  function transfer(fd: number, vectors: number, count: number, result: number) {
    const view = new DataView(memory.buffer);
    let size = 0;
    for (let i = 0; i < count; i++) {
      const address = view.getUint32(vectors + 8 * i, true);
      const length = view.getUint32(vectors + 8 * i + 4, true);
      const bytes = new Uint8Array(memory.buffer, address, length);
      if (fd === 0) {
        const chunk = input.subarray(offset, offset + length);
        bytes.set(chunk);
        offset += chunk.length;
        size += chunk.length;
        if (offset === input.length) break;
      } else {
        output += decoder.decode(bytes, { stream: true });
        size += length;
      }
    }
    view.setUint32(result, size, true);
    return 0;
  }

  const { exports } = new WebAssembly.Instance(module, {
    wasi_snapshot_preview1: {
      environ_sizes_get(count: number, size: number) {
        const view = new DataView(memory.buffer);
        view.setUint32(count, 0, true);
        view.setUint32(size, 0, true);
        return 0;
      },
      environ_get: () => 0,
      fd_read: (fd: number, vectors: number, count: number, result: number) =>
        fd === 0 ? transfer(fd, vectors, count, result) : 8, // BADF
      fd_write: (fd: number, vectors: number, count: number, result: number) =>
        fd === 1 ? transfer(fd, vectors, count, result) : 8,
      proc_exit() {
        throw new Error('Demo exited unexpectedly');
      }
    }
  });
  const memory = exports.memory as WebAssembly.Memory;
  (exports._start as () => void)();
  return output + decoder.decode();
}

export const maxPathBytes = 96;

export function query(module: WebAssembly.Module, path: string) {
  const input = new TextEncoder().encode(path);
  if (input.length > maxPathBytes) return null;
  const response = run(module, input);
  if (!response) return null;
  const [canonical, ...fields] = response.split('\0');
  if (fields.length % 2 !== 0) throw new Error('Incomplete demo result');
  const matches = [];
  for (let i = 0; i < fields.length; i += 2) {
    matches.push({ raw: fields[i], decoded: fields[i + 1] });
  }
  return { path: canonical, matches };
}
