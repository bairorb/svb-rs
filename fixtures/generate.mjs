// Run from the repository root. Pass a local checkout of kinti/svb v0.3.0.
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import { deflateRawSync } from 'node:zlib';
import assert from 'node:assert/strict';

const dir = process.argv[2];
if (!dir) throw Error('Usage: node fixtures/generate.mjs ../svb');
const { encode } = await import(pathToFileURL(resolve(dir, 'src/encoder.js')));
const options = { generator: 'svb-rs/fixtures', deflate: data => deflateRawSync(data, { level: 9 }) };
for (const name of ['offset', 'mixed', 'curves', 'grid']) {
  const path = 'fixtures/' + name;
  let svg;
  if (name === 'grid') {
    const cells = Array.from({ length: 256 }, (_, i) =>
      `<path d="M${16 * (i % 16)} ${16 * Math.floor(i / 16)}h10v8h-10z"/>`);
    svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><g transform="translate(10 6) scale(2)">${cells.join('\n')}</g></svg>\n`;
    writeFileSync(path + '.svg', svg);
  } else {
    svg = readFileSync(path + '.svg', 'utf8');
  }
  const { bytes, stats, warnings } = encode(svg, options);
  assert.deepEqual(warnings, []);
  assert.equal(stats.version, 2);
  if (name !== 'curves') assert.equal(stats.templates, 1);
  writeFileSync(path + '.svb', bytes);
}
