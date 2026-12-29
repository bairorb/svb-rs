import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { createRenderer } from './svb.mjs';

const load = name => readFileSync(new URL(name, import.meta.url));
const render = await createRenderer(load('./wasm/target/wasm32-unknown-unknown/release/svb_web.wasm'));
const input = load('../fixtures/offset.svb');
const first = render(input);
assert.deepEqual([first.width, first.height], [160, 64]);
assert.equal(first.rgba.length, 160 * 64 * 4);
assert.equal(first.rgba.filter((v, i) => i % 4 === 3 && v === 255).length, 768);
assert.equal(first.generator, 'svb-rs/fixtures');
assert.throws(() => render(input, 4097), RangeError);
assert.throws(() => render(input.subarray(0, 4)), /truncated/);
const icon = render(load('../fixtures/v01-icon.svb'), 512);
assert.equal(icon.rgba.length, 512 * 512 * 4);
assert.deepEqual(render(input), first);
console.log('WASM checks passed');
