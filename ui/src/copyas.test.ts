import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FORMS, nth, writtenAs } from './copyas.ts';
import type { Form, Written } from './copyas.ts';

const text = (form: Form, value: unknown): string => {
  const written = writtenAs(form, value);
  assert.ok('text' in written, `expected ${form} to write ${JSON.stringify(value)}, got ${JSON.stringify(written)}`);
  return written.text;
};
const cannot = (form: Form, value: unknown): string => {
  const written: Written = writtenAs(form, value);
  assert.ok('cannot' in written, `expected ${form} not to write ${JSON.stringify(value)}, got ${JSON.stringify(written)}`);
  return written.cannot;
};

/** The cases every form is asked: each a value and what it is about. */
const SHAPES: [string, unknown][] = [
  ['nesting', { a: { b: { c: 1 } } }],
  ['lists of lists', { grid: [[1, 2], [3, [4]]] }],
  ['unicode', { naïve: 'café ✓ 日本 😀' }],
  ['keys with spaces or dots', { 'a key': 1, 'a.b': 2 }],
  ['numbers that read as text', { zip: '01234', version: '1.10', big: 12345678901234567890 }],
  ['empty objects and lists', { none: {}, nothing: [] }],
  ['null', { gone: null }],
  ['booleans', { yes: true, no: false }],
  ['multi-line strings', { note: 'one\ntwo\n' }],
];

test('the menu offers JSON, YAML, TOML, XML and CSV, in that order', () => {
  assert.deepEqual(
    FORMS.map((one) => one.name),
    ['JSON', 'YAML', 'TOML', 'XML', 'CSV'],
  );
});

test('JSON is the value as JSON writes it, read back the same for every shape', () => {
  for (const [what, value] of SHAPES) assert.deepEqual(JSON.parse(text('json', value)), value, what);
  assert.equal(text('json', 'plain words'), '"plain words"\n');
  assert.equal(text('json', null), 'null\n');
});

test('YAML writes each shape as a reader of YAML reads it', () => {
  const cases: [string, unknown, string][] = [
    ['nesting', { a: { b: { c: 1 } } }, 'a:\n  b:\n    c: 1\n'],
    ['lists of lists', { grid: [[1, 2], [3, [4]]] }, 'grid:\n  - - 1\n    - 2\n  - - 3\n    - - 4\n'],
    ['objects in a list', [{ name: 'Tea', price: 3 }, { name: 'Cake' }], '- name: Tea\n  price: 3\n- name: Cake\n'],
    ['unicode bare', { naïve: 'café ✓ 日本 😀' }, 'naïve: café ✓ 日本 😀\n'],
    ['keys with spaces or dots', { 'a key': 1, 'a.b': 2, 'x: y': 3 }, 'a key: 1\na.b: 2\n"x: y": 3\n'],
    ['numbers that read as text quoted', { zip: '01234', version: '1.10', when: '2026-12-07', big: 1e21 }, 'zip: "01234"\nversion: "1.10"\nwhen: "2026-12-07"\nbig: 1.0e+21\n'],
    ['words that read as other things quoted', { a: 'true', b: 'null', c: 'no', d: '~', e: '', f: ' padded' }, 'a: "true"\nb: "null"\nc: "no"\nd: "~"\ne: ""\nf: " padded"\n'],
    ['signs that begin something else quoted', { a: '- x', b: '#tag', c: '*star', d: 'a #b', e: "it's" }, 'a: "- x"\nb: "#tag"\nc: "*star"\nd: "a #b"\ne: it\'s\n'],
    ['empty objects and lists', { none: {}, nothing: [], in: [{}, []] }, 'none: {}\nnothing: []\nin:\n  - {}\n  - []\n'],
    ['numbers with an exponent with a point in it', { small: 1e-7, half: 1.5e-7, minus: -1e-7 }, 'small: 1.0e-7\nhalf: 1.5e-7\nminus: -1.0e-7\n'],
    ['null and booleans', { gone: null, yes: true, no: false }, 'gone: null\n"yes": true\n"no": false\n'],
    ['a multi-line string as a block, its last line break kept', { note: 'one\ntwo\n' }, 'note: |\n  one\n  two\n'],
    ['a multi-line string with no last line break', { note: 'one\n\ntwo' }, 'note: |-\n  one\n\n  two\n'],
    ['a multi-line string with more line breaks at its end', { note: 'one\n\n' }, 'note: |+\n  one\n\n'],
    ['a multi-line string that begins with a space quoted', { note: '  one\ntwo' }, 'note: "  one\\ntwo"\n'],
    ['a string with a carriage return quoted', { note: 'a\r\nb' }, 'note: "a\\r\\nb"\n'],
    ['a control character escaped', { bell: 'a\u0007b', del: 'a\u007fb' }, 'bell: "a\\u0007b"\ndel: "a\\x7fb"\n'],
    ['a block in a list', ['one\ntwo'], '- |-\n  one\n  two\n'],
    ['a value alone', 'plain words', 'plain words\n'],
    ['a number alone', 4, '4\n'],
    ['an empty object alone', {}, '{}\n'],
    ['an empty list alone', [], '[]\n'],
    ['null alone', null, 'null\n'],
  ];
  for (const [what, value, expected] of cases) assert.equal(text('yaml', value), expected, what);
});

test('TOML writes keys before tables, a list of objects as tables one after another, and quotes what is no bare key', () => {
  const cases: [string, unknown, string][] = [
    ['nesting: a table with only tables in it has no head of its own', { a: { b: { c: 1 } } }, '[a.b]\nc = 1\n'],
    ['keys first, then tables', { table: { x: 1 }, name: 'shop' }, 'name = "shop"\n\n[table]\nx = 1\n'],
    ['lists of lists', { grid: [[1, 2], [3, [4]]] }, 'grid = [[1, 2], [3, [4]]]\n'],
    ['a list of objects', { rows: [{ name: 'Tea', price: 3 }, { name: 'Cake', sizes: { small: 1 } }] }, '[[rows]]\nname = "Tea"\nprice = 3\n\n[[rows]]\nname = "Cake"\n\n[rows.sizes]\nsmall = 1\n'],
    ['objects mixed with other values in a list are inline', { mixed: [1, { a: 2 }] }, 'mixed = [1, { a = 2 }]\n'],
    ['unicode', { naïve: 'café ✓ 日本 😀' }, '"naïve" = "café ✓ 日本 😀"\n'],
    ['keys with spaces or dots quoted', { 'a key': 1, 'a.b': 2, 'in-dash_ok': 3, '': 4 }, '"a key" = 1\n"a.b" = 2\nin-dash_ok = 3\n"" = 4\n'],
    ['a key with a dot in a head', { 'a.b': { c: 1 } }, '["a.b"]\nc = 1\n'],
    ['numbers: whole, a fraction, too large to be whole exactly', { n: 3, f: 0.5, e: 1e-7, big: 12345678901234567890, huge: 1e21 }, 'n = 3\nf = 0.5\ne = 1e-7\nbig = 12345678901234567000.0\nhuge = 1e+21\n'],
    ['numbers that read as text stay text', { zip: '01234' }, 'zip = "01234"\n'],
    ['empty objects and lists', { none: {}, nothing: [] }, 'none = {}\nnothing = []\n'],
    ['booleans', { yes: true, no: false }, 'yes = true\nno = false\n'],
    ['a multi-line string in triple quotes, its quotes and backslashes escaped', { note: 'say "hi"\nC:\\dir\n' }, 'note = """\nsay \\"hi\\"\nC:\\\\dir\n"""\n'],
    ['a multi-line string in a list on one line', { notes: ['a\nb'] }, 'notes = ["a\\nb"]\n'],
    ['a control character escaped', { bell: 'a\u0007b\tc' }, 'bell = "a\\u0007b\\tc"\n'],
  ];
  for (const [what, value, expected] of cases) assert.equal(text('toml', value), expected, what);
});

test('TOML leaves out a key that is null and says so, and cannot write a null in a list, a top that is no table, or nothing', () => {
  assert.deepEqual(writtenAs('toml', { a: 1, gone: null, in: { also: null, b: 2 } }), { text: 'a = 1\n\n[in]\nb = 2\n', left: 'Leaves out 2 keys that are null: TOML has no null.' });
  assert.deepEqual(writtenAs('toml', { a: 1, list: [{ x: null, y: 1 }] }), { text: 'a = 1\n\n[[list]]\ny = 1\n', left: 'Leaves out 1 key that is null: TOML has no null.' });
  // A table whose keys were all null is still there, empty.
  assert.deepEqual(writtenAs('toml', { a: { b: null } }), { text: '[a]\n', left: 'Leaves out 1 key that is null: TOML has no null.' });
  assert.match(cannot('toml', { list: [1, null, 3] }), /A list holds a null \(list\[1\]\).*would move what comes after it/);
  assert.match(cannot('toml', { deep: { list: [[null]] } }), /deep\.list\[0\]\[0\]/);
  assert.equal(cannot('toml', [1, 2]), 'TOML needs a table at the top, and this is a list.');
  assert.equal(cannot('toml', 'words'), 'TOML needs a table at the top, and this is a text.');
  assert.equal(cannot('toml', null), 'TOML needs a table at the top, and this is nothing (null).');
  assert.match(cannot('toml', {}), /empty/);
  assert.match(cannot('toml', { gone: null }), /Every key in it is null/);
  assert.match(cannot('toml', { half: '\ud800' }), /half of a character/);
});

test('XML has one root, value, each key its element or an item with the key kept, and its text escaped', () => {
  const head = '<?xml version="1.0" encoding="UTF-8"?>\n';
  const cases: [string, unknown, string][] = [
    ['nesting', { a: { b: { c: 1 } } }, '<value>\n  <a>\n    <b>\n      <c>1</c>\n    </b>\n  </a>\n</value>\n'],
    ['lists of lists', [[1, 2], [3]], '<value>\n  <item>\n    <item>1</item>\n    <item>2</item>\n  </item>\n  <item>\n    <item>3</item>\n  </item>\n</value>\n'],
    ['unicode, as a name and as text', { naïve: 'café ✓ 日本 😀' }, '<value>\n  <naïve>café ✓ 日本 😀</naïve>\n</value>\n'],
    ['keys with spaces or dots', { 'a key': 1, 'a.b': 2, '.dot': 3, '1st': 4, 'ns:x': 5, xmlish: 6, item: 7 }, '<value>\n  <item key="a key">1</item>\n  <a.b>2</a.b>\n  <item key=".dot">3</item>\n  <item key="1st">4</item>\n  <item key="ns:x">5</item>\n  <item key="xmlish">6</item>\n  <item key="item">7</item>\n</value>\n'],
    ['a key with what an attribute escapes', { 'say "a" & <b>\n': 1 }, '<value>\n  <item key="say &quot;a&quot; &amp; &lt;b&gt;&#10;">1</item>\n</value>\n'],
    ['text escaped', { t: 'a < b && c > d ]]> "q"' }, '<value>\n  <t>a &lt; b &amp;&amp; c &gt; d ]]&gt; "q"</t>\n</value>\n'],
    ['numbers that read as text', { zip: '01234', n: 1.5 }, '<value>\n  <zip>01234</zip>\n  <n>1.5</n>\n</value>\n'],
    ['empty objects and lists, and an empty text', { none: {}, nothing: [], blank: '' }, '<value>\n  <none/>\n  <nothing/>\n  <blank></blank>\n</value>\n'],
    ['null and booleans', { gone: null, yes: true }, '<value>\n  <gone null="true"/>\n  <yes>true</yes>\n</value>\n'],
    ['a multi-line string kept, its carriage return as a reference', { note: 'one\r\ntwo' }, '<value>\n  <note>one&#13;\ntwo</note>\n</value>\n'],
    ['a value alone', 'words', '<value>words</value>\n'],
    ['null alone', null, '<value null="true"/>\n'],
  ];
  for (const [what, value, expected] of cases) assert.equal(text('xml', value), head + expected, what);
  assert.match(cannot('xml', { bell: 'a\u0007b' }), /control character/);
  assert.match(cannot('xml', { 'a\u0001': 1 }), /control character/);
});

test('CSV is a list of rows: the header every key in the order first seen, each cell quoted where it must be', () => {
  const cases: [string, unknown, string][] = [
    ['the union of keys, first seen first', [{ name: 'Tea', price: 3 }, { price: 4, size: 'L', name: 'Cake' }], 'name,price,size\r\nTea,3,\r\nCake,4,L\r\n'],
    ['null and a missing key are empty cells', [{ a: null, b: 1 }, { b: 2 }], 'a,b\r\n,1\r\n,2\r\n'],
    ['booleans and numbers as written', [{ ok: true, n: 1.5, big: 1e21 }], 'ok,n,big\r\ntrue,1.5,1e+21\r\n'],
    ['numbers that read as text as they are', [{ zip: '01234' }], 'zip\r\n01234\r\n'],
    ['quoted: commas, quotes, line breaks, spaces at an end', [{ a: 'x,y', b: 'say "hi"', c: 'one\ntwo', d: ' pad' }], 'a,b,c,d\r\n"x,y","say ""hi""","one\ntwo"," pad"\r\n'],
    ['keys with spaces or dots, and unicode', [{ 'a key': 1, 'a.b': 2, naïve: 'café ✓' }], 'a key,a.b,naïve\r\n1,2,café ✓\r\n'],
    ['a header that needs quoting', [{ 'x,y': 1 }], '"x,y"\r\n1\r\n'],
  ];
  for (const [what, value, expected] of cases) assert.equal(text('csv', value), expected, what);
});

test('CSV cannot write what is no list of rows, and says which row is not', () => {
  assert.equal(cannot('csv', { a: 1 }), 'CSV needs a list of rows, and this is an object.');
  assert.equal(cannot('csv', 'words'), 'CSV needs a list of rows, and this is a text.');
  assert.match(cannot('csv', []), /no rows/);
  assert.equal(cannot('csv', [{ a: 1 }, 2]), 'CSV needs each row to be an object of fields, and the 2nd is a number.');
  assert.equal(cannot('csv', [[1, 2]]), 'CSV needs each row to be an object of fields, and the 1st is a list.');
  assert.equal(cannot('csv', [{ a: 1 }, { b: { c: 1 } }]), 'A cell holds no object, and the 2nd row\'s "b" is one.');
  assert.equal(cannot('csv', [{ tags: [] }]), 'A cell holds no list, and the 1st row\'s "tags" is one.');
  assert.match(cannot('csv', [{}, {}]), /no fields/);
});

test('every shape is written by every form that can say it, and those that cannot say why', () => {
  for (const [what, value] of SHAPES) {
    for (const { form } of FORMS) {
      const written = writtenAs(form, value);
      if ('cannot' in written) assert.ok(written.cannot.endsWith('.') && written.cannot.length > 10, `${form} ${what}: ${written.cannot}`);
      else assert.ok(written.text.endsWith('\n'), `${form} ${what}`);
    }
  }
});

test('the nth counts as a sentence does', () => {
  assert.deepEqual([1, 2, 3, 4, 11, 12, 13, 21, 22, 101, 111].map(nth), ['1st', '2nd', '3rd', '4th', '11th', '12th', '13th', '21st', '22nd', '101st', '111th']);
});
