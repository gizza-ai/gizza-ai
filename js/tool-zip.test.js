import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { crc32, uniqueNames, zipBlobs } from '../tools/generator/assets/runtime/tool-zip.js';

test('crc32 matches the published check value', () => {
  assert.equal(crc32(new TextEncoder().encode('123456789')), 0xcbf43926);
});

test('names are unique and safe to extract', () => {
  assert.deepEqual(uniqueNames(['a.png', 'A.png', 'a.png', '../x', '']), ['a.png', 'A (2).png', 'a (3).png', '_x', 'file']);
});

test('Python can read the archive back', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'zip-'));
  try {
    const zip = await zipBlobs([
      { name: 'été.txt', blob: new Blob(['hello']) },
      { name: 'b.bin', blob: new Blob([new Uint8Array(70000).fill(7)]) },
      { name: 'empty', blob: new Blob([]) },
    ], new Date(2026, 11, 23, 10, 20, 30));
    const path = join(dir, 't.zip');
    writeFileSync(path, Buffer.from(await zip.arrayBuffer()));
    const out = execFileSync('python3', ['-c',
      'import zipfile,sys,json;z=zipfile.ZipFile(sys.argv[1]);assert z.testzip() is None;print(json.dumps([[i.filename,i.file_size,list(i.date_time)] for i in z.infolist()]))', path]);
    assert.deepEqual(JSON.parse(out), [
      ['été.txt', 5, [2026, 12, 23, 10, 20, 30]],
      ['b.bin', 70000, [2026, 12, 23, 10, 20, 30]],
      ['empty', 0, [2026, 12, 23, 10, 20, 30]],
    ]);
  } finally {
    rmSync(dir, { recursive: true });
  }
});
