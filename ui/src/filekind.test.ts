import assert from 'node:assert/strict';
import { test } from 'node:test';
import { kindOf } from './filekind.ts';

test("a file's kind is what its name ends in, in capitals", () => {
  assert.equal(kindOf('notes.txt', 'text/plain'), 'TXT');
  assert.equal(kindOf('Museum-Quality Matte Paper Poster.pdf', 'application/pdf'), 'PDF');
  assert.equal(kindOf('archive.tar.gz', 'application/gzip'), 'GZ');
  assert.equal(kindOf('clip.webm', 'video/webm'), 'WEBM');
});

test('a name that ends in nothing a kind is read from says its type, as people know it', () => {
  assert.equal(kindOf('report', 'application/pdf'), 'PDF');
  assert.equal(kindOf('data', 'text/csv; charset=utf-8'), 'CSV');
  assert.equal(kindOf('page', 'text/html'), 'HTML');
  assert.equal(kindOf('sheet', 'application/x-yaml'), 'YAML');
  assert.equal(kindOf('a long name.withalongending', 'application/octet-stream'), 'File');
  assert.equal(kindOf('voice', 'audio/ogg'), 'OGG');
  assert.equal(kindOf('film', 'video/quicktime-long'), 'Video');
  assert.equal(kindOf('', ''), 'File');
});
