import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { query } from '../src/lib/query.ts';

const bytes = await readFile(new URL('target/wasm32-wasip1/release/er7-paths.wasm', import.meta.url));
const wasm = await WebAssembly.compile(bytes);

test('returns all values in order, including an escape, empty, and explicit null', () => {
  assert.deepEqual(query(wasm, 'OBX-5'), {
    path: 'OBX-5',
    matches: [
      { raw: '187', decoded: '187' },
      { raw: 'A\\F\\B', decoded: 'A|B' },
      { raw: '', decoded: '' },
      { raw: '""', decoded: '' }
    ]
  });
  assert.deepEqual(query(wasm, 'PID-99'), { path: 'PID-99', matches: [] });
});

test('normalizes the path and respects repetitions, occurrences, and literal headers', () => {
  assert.deepEqual(query(wasm, ' PID.13[2].1 '), {
    path: 'PID-13[2].1',
    matches: [{ raw: '555-0199', decoded: '555-0199' }]
  });
  assert.equal(query(wasm, 'PID-13.1').matches.length, 2);
  assert.equal(query(wasm, 'OBX[2]-5').matches[0].decoded, 'A|B');
  assert.equal(query(wasm, 'MSH-2').matches[0].decoded, '^~\\&');
});

test('rejects bad paths and oversized input without affecting the next query', () => {
  for (const path of ['', 'OBX[0]-5', 'PID-0', 'PID-5.1\nPID-3', 'A'.repeat(97), 'é'.repeat(49)]) {
    assert.equal(query(wasm, path), null);
  }
  assert.deepEqual(query(wasm, 'A'.repeat(96)).matches, []);
  assert.equal(query(wasm, 'PID-5.1').matches[0].raw, 'EVERYWOMAN');
});
