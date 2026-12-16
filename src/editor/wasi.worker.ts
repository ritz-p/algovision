// A command module can access stdin, bounded stdout/stderr and random bytes.
// No inherited environment, file descriptors, clock, network or filesystem.
export {};
self.onmessage = async ({
  data,
}: {
  data: { bytes: ArrayBuffer; stdin: string };
}) => {
  const input = new TextEncoder().encode(data.stdin),
    out = new Uint8Array(1048576),
    err = new Uint8Array(8192);
  let cursor = 0,
    used = 0,
    errors = 0,
    memory: WebAssembly.Memory;
  const view = () => new DataView(memory.buffer);
  function sizes(n: number, bytes: number) {
    view().setUint32(n, 0, true);
    view().setUint32(bytes, 0, true);
    return 0;
  }
  const exit = {};
  const wasi: Record<string, (...args: number[]) => number> = {
    args_sizes_get: sizes,
    environ_sizes_get: sizes,
    args_get: () => 0,
    environ_get: () => 0,
    random_get(ptr, len) {
      // WASI pointers and lengths are unsigned, passed to JS as signed i32.
      const start = ptr >>> 0,
        size = len >>> 0,
        buffer = memory.buffer;
      if (start + size > buffer.byteLength) return 21; // ERRNO_FAULT
      // Web Crypto accepts at most 64 KiB per call.
      const chunk = 65536;
      for (let offset = 0; offset < size; offset += chunk) {
        crypto.getRandomValues(
          new Uint8Array(
            buffer,
            start + offset,
            Math.min(chunk, size - offset),
          ),
        );
      }
      return 0;
    },
    proc_exit(code) {
      if (code) throw Error("終了コード " + code);
      throw exit;
    },
    fd_fdstat_get(fd, p) {
      if (fd > 2) return 8;
      new Uint8Array(memory.buffer, p, 24).fill(0);
      view().setUint8(p, 2);
      return 0;
    },
    fd_read(fd, ptr, n, written) {
      if (fd !== 0) return 8;
      const start = cursor,
        v = view();
      for (let i = 0; i < n && cursor < input.length; i++) {
        const at = v.getUint32(ptr + i * 8, true),
          size = v.getUint32(ptr + i * 8 + 4, true);
        const chunk = input.subarray(cursor, cursor + size);
        new Uint8Array(memory.buffer, at, chunk.length).set(chunk);
        cursor += chunk.length;
      }
      v.setUint32(written, cursor - start, true);
      return 0;
    },
    fd_write(fd, ptr, n, written) {
      if (fd !== 1 && fd !== 2) return 8;
      const v = view();
      let total = 0;
      for (let i = 0; i < n; i++) {
        const part = new Uint8Array(
          memory.buffer,
          v.getUint32(ptr + i * 8, true),
          v.getUint32(ptr + i * 8 + 4, true),
        );
        if (fd === 1) {
          if (used + part.length > out.length)
            throw Error("出力が1 MiBを超えました");
          out.set(part, used);
          used += part.length;
        } else {
          const chunk = part.subarray(0, err.length - errors);
          err.set(chunk, errors);
          errors += chunk.length;
        }
        total += part.length;
      }
      v.setUint32(written, total, true);
      return 0;
    },
  };
  try {
    const mod = await WebAssembly.compile(data.bytes);
    for (const entry of WebAssembly.Module.imports(mod)) {
      if (
        entry.module !== "wasi_snapshot_preview1" ||
        entry.kind !== "function"
      )
        throw Error("未対応のインポート");
      if (!Object.hasOwn(wasi, entry.name)) wasi[entry.name] = () => 76;
    }
    const instance = await WebAssembly.instantiate(mod, {
      wasi_snapshot_preview1: wasi,
    });
    memory = instance.exports.memory as WebAssembly.Memory;
    try {
      (instance.exports._start as () => void)();
    } catch (e) {
      if (e !== exit) throw e;
    }
    self.postMessage({
      output: new TextDecoder().decode(out.subarray(0, used)),
    });
  } catch (e) {
    self.postMessage({
      error:
        String(e) + " " + new TextDecoder().decode(err.subarray(0, errors)),
    });
  }
};
