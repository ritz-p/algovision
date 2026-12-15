// GIF89a with a global 3:3:2 RGB palette. Reset before 512 entries so all
// LZW codes stay 9 bits, including for flat colour runs in the background.
export function gif(width: number, height: number) {
  const bytes: number[] = [];
  const word = (n: number) => bytes.push(n & 255, n >> 8);
  bytes.push(71, 73, 70, 56, 57, 97);
  word(width);
  word(height);
  bytes.push(247, 0, 0);
  for (let i = 0; i < 256; i++)
    bytes.push(
      Math.round(((i >> 5) * 255) / 7),
      Math.round((((i >> 2) & 7) * 255) / 7),
      (i & 3) * 85,
    );
  bytes.push(
    33,
    255,
    11,
    ...new TextEncoder().encode("NETSCAPE2.0"),
    3,
    1,
    0,
    0,
    0,
  );
  function add(pixels: Uint8ClampedArray) {
    bytes.push(33, 249, 4, 4, 25, 0, 0, 0, 44, 0, 0, 0, 0);
    word(width);
    word(height);
    bytes.push(0, 8);
    const chunk: number[] = [],
      dict = new Map<number, number>();
    let buffer = 0,
      bits = 0,
      prev = -1;
    function flush() {
      if (chunk.length) bytes.push(chunk.length, ...chunk);
      chunk.length = 0;
    }
    function push(b: number) {
      chunk.push(b);
      if (chunk.length === 255) flush();
    }
    function emit(code: number) {
      buffer |= code << bits;
      bits += 9;
      while (bits >= 8) {
        push(buffer & 255);
        bits -= 8;
        buffer >>>= 8;
      }
    }
    emit(256);
    for (let i = 0; i < pixels.length; i += 4) {
      const p =
        (pixels[i] & 224) | ((pixels[i + 1] & 224) >> 3) | (pixels[i + 2] >> 6);
      if (prev < 0) {
        prev = p;
        continue;
      }
      const key = (prev << 8) | p,
        found = dict.get(key);
      if (found !== undefined) {
        prev = found;
        continue;
      }
      emit(prev);
      if (dict.size >= 248) {
        emit(256);
        dict.clear();
      } else dict.set(key, 258 + dict.size);
      prev = p;
    }
    if (prev >= 0) emit(prev);
    emit(257);
    if (bits) push(buffer);
    flush();
    bytes.push(0);
  }
  return {
    add,
    finish() {
      bytes.push(59);
      return new Blob([Uint8Array.from(bytes)], { type: "image/gif" });
    },
  };
}
