// Synchronous calls on one instance. Use a Web Worker for large batches.
export async function createRenderer(bytes) {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const w = instance.exports;
  const decoder = new TextDecoder();
  return function render(input, side = 160) {
    if (!Number.isInteger(side) || side < 1 || side > 4096) throw RangeError('Invalid size');
    const data = input instanceof Uint8Array ? input : new Uint8Array(input);
    if (!data.length || data.length > 2097152) throw RangeError('Expected 1 byte to 2 MiB');
    const pos = w.reserve(data.length);
    if (!pos) throw Error('Failed to reserve input');
    new Uint8Array(w.memory.buffer, pos, data.length).set(data);
    const ptr = w.render(side);
    const msg = decoder.decode(new Uint8Array(w.memory.buffer, w.message(), w.length()));
    if (!ptr) throw Error(msg);
    const width = w.width(), height = w.height();
    const rgba = new Uint8ClampedArray(w.memory.buffer, ptr, 4 * width * height).slice();
    return { rgba, width, height, generator: msg || null };
  };
}
