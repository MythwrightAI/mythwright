import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';
import { readDoc } from './contracttoml.ts';
import type { Doc, Toml } from './contracttoml.ts';
import { APPROVE, DELETES, KINDS, SOURCE_KINDS, formOf, newField, placed, writeForm } from './contractform.ts';

const examples = new URL('../../examples/insights/', import.meta.url);
const contracts = readdirSync(examples)
  .filter((name) => name.endsWith('.toml'))
  .map((name) => ({ name, text: readFileSync(new URL(name, examples), 'utf8') }));

/** What a contract means: each table's parts and each array's items, as plain values. */
function meaning(doc: Doc): Record<string, Toml> {
  const out: Record<string, Toml> = {};
  for (const section of doc.sections) {
    const parts = Object.fromEntries(section.entries.map((one) => [one.key, one.value]));
    if (section.kind === 'root') Object.assign(out, parts);
    else if (section.kind === 'table') out[section.name] = parts;
    else ((out[section.name] ??= []) as Toml[]).push(parts);
  }
  return out;
}

test('every example contract is read into the form and written back the same bytes where nothing changed', () => {
  assert.ok(contracts.length >= 5);
  for (const { name, text } of contracts) {
    const { doc, form } = formOf(text);
    assert.equal(writeForm(doc, form, structuredClone(form)), text, name);
    assert.ok(form.name && form.fills && form.fields.length > 0, name);
  }
});

test('the build times example is shown as its parts, and what the form does not show is counted for the Text', () => {
  const { form } = formOf(contracts.find((one) => one.name === 'build-times.toml')!.text);
  assert.equal(form.name, 'Build times');
  assert.equal(form.fills, 'build-times');
  assert.equal(form.kind, 'event');
  assert.equal(form.topic, 'build.ran');
  assert.equal(form.blueprint, 'insights-shaping');
  assert.equal(form.with, '{ shapes = "build" }');
  assert.deepEqual(form.fields[4], { block: 4, from: 'kind', to: 'kind', kind: 'choice', of: 'build, check, lints, client, install, package, measured', description: '' });
  // `change` twice and `colours` twice.
  assert.equal(form.more, 4);
});

test('a change in the form changes only its lines, keeping comments, order and the parts it does not show', () => {
  for (const { name, text } of contracts) {
    const { doc, form } = formOf(text);
    const now = structuredClone(form);
    now.name = `${form.name} again`;
    now.topic = 'other.topic';
    now.fields[0]!.description = 'What it is called';
    const out = writeForm(doc, form, now);
    const before = meaning(doc);
    const after = meaning(readDoc(out));
    (before as any).name = now.name;
    (before as any).source.topic = 'other.topic';
    (before as any).fields[0].description = 'What it is called';
    assert.deepEqual(after, before, name);
    // Every comment is still there, in its order.
    const comments = (one: string) => one.split('\n').filter((line) => line.trim().startsWith('#'));
    assert.deepEqual(comments(out), comments(text), name);
  }
});

test('fields added, taken out and put in another order keep their own comments and parts', () => {
  const text = contracts.find((one) => one.name === 'build-times.toml')!.text;
  const { doc, form } = formOf(text);
  const now = structuredClone(form);
  const warmth = now.fields.findIndex((one) => one.to === 'warmth');
  const [moved] = now.fields.splice(warmth, 1);
  now.fields.unshift(moved!);
  now.fields.splice(1, 1);
  now.fields.push({ ...newField(), from: 'size', to: 'size', kind: 'number' });
  const out = writeForm(doc, form, now);
  const again = formOf(out);
  assert.deepEqual(
    again.form.fields.map((one) => one.to),
    now.fields.map((one) => one.to),
  );
  const first = readDoc(out).sections.find((one) => one.kind === 'array')!;
  assert.ok(first.lead.some((line) => line.includes('warm')), 'the comment above warmth goes with it');
  assert.deepEqual((meaning(readDoc(out)).fields as any)[0].colours, { warm: 'yellow', cold: 'blue' });
  assert.deepEqual((meaning(readDoc(out)).fields as any).at(-1), { from: 'size', to: 'size', kind: 'number' });
  assert.equal(again.form.more, form.more, 'nothing the form does not show is lost');
  assert.ok(!out.includes('\n\n\n'));
});

test('a new contract from the form alone is written whole, and a shape taken out goes', () => {
  const { doc, form } = formOf('');
  const now = { ...structuredClone(form), name: 'Sales', fills: 'sales', kind: 'event', topic: 'sale.made', fields: [{ ...newField(), from: 'amount', to: 'amount', kind: 'number' }] };
  const out = writeForm(doc, form, now);
  assert.deepEqual(meaning(readDoc(out)), { name: 'Sales', fills: 'sales', source: { kind: 'event', topic: 'sale.made' }, fields: [{ from: 'amount', to: 'amount', kind: 'number' }] });
  const shaped = formOf(contracts.find((one) => one.name === 'deployments.toml')!.text);
  const unshaped = writeForm(shaped.doc, shaped.form, { ...structuredClone(shaped.form), blueprint: '', with: '' });
  assert.ok(!unshaped.includes('[shape]'));
});

test('a file source is written with its path, when and key, and the event topic goes', () => {
  const { doc, form } = formOf(contracts[0]!.text);
  const now = { ...structuredClone(form), kind: 'file', path: 'data/sales.csv', when: 'every 1h', key: 'title' };
  const out = meaning(readDoc(writeForm(doc, form, now))) as any;
  assert.deepEqual(out.source, { kind: 'file', path: 'data/sales.csv' });
  assert.equal(out.sync.when, 'every 1h');
  assert.equal(out.sync.key, 'title');
});

test('a choice is written as a list of options and a record as the one table it names', () => {
  const { doc, form } = formOf('name = "A"\nfills = "a"\n\n[[fields]]\nfrom = "x"\nto = "x"\nkind = "text"\n');
  const now = structuredClone(form);
  now.fields[0] = { ...now.fields[0]!, kind: 'choice', of: 'up, down' };
  assert.deepEqual((meaning(readDoc(writeForm(doc, form, now))).fields as any)[0].of, ['up', 'down']);
  now.fields[0] = { ...now.fields[0]!, kind: 'record', of: 'board' };
  assert.equal((meaning(readDoc(writeForm(doc, form, now))).fields as any)[0].of, 'board');
});

test('what cannot be read as a form says so in a sentence', () => {
  assert.throws(() => formOf('name = """many\nlines"""'), /three quotes/);
  assert.throws(() => formOf('[source\nkind = "event"'), /no table's head/);
  assert.throws(() => formOf('name = "A" fills'), /after its value/);
});

test('a list over many lines and a string with escapes are read, and kept as written', () => {
  const text = 'name = "A \\"quoted\\" \\u00e9"\nfills = \'a\'\n\n[source]\nkind = "event"\ntopic = "x.y"\nitems = "items"\nwhere = [\n  { field = "service", in = ["a"] }, # the shop\n  { field = "status", is = "error" },\n]\n';
  const { doc, form } = formOf(text);
  assert.equal(form.name, 'A "quoted" é');
  assert.equal(form.more, 2);
  assert.deepEqual((meaning(doc).source as any).where, [{ field: 'service', in: ['a'] }, { field: 'status', is: 'error' }]);
  assert.equal(writeForm(doc, form, { ...structuredClone(form), topic: 'x.z' }), text.replace('"x.y"', '"x.z"'));
});

test('the words the form offers are those the daemon takes', () => {
  const rust = readFileSync(new URL('../../crates/typed/src/contract.rs', import.meta.url), 'utf8');
  const list = (name: string) => JSON.parse(`[${new RegExp(`pub const ${name}: \\[&str; \\d+\\] = \\[([^\\]]*)\\]`).exec(rust)![1]!.replace(/,\s*$/, '')}]`);
  assert.deepEqual([...KINDS], list('KINDS'));
  assert.deepEqual([...SOURCE_KINDS], list('SOURCES').slice(0, 2));
  assert.ok(rust.includes(`[${APPROVE.map((one) => JSON.stringify(one)).join(', ')}].contains(&sync.approve`));
  assert.ok(rust.includes(`[${DELETES.map((one) => JSON.stringify(one)).join(', ')}].contains(&sync.deletes`));
});

test('each sentence the daemon refused with is put at the part of the form it names', () => {
  const message =
    '`[source] topic` is `Build`, which is no topic: lowercase words joined by dots, as `build.ran`; the field `took` is a `num`, which is none of text, number; the field `Bad Name` is no name of a field; field 3 says no `to`: the table\'s field it is written to; `name` is what the pipeline is called: `name = "Build times"`; `[keep] days` is how many days';
  assert.deepEqual(
    placed(message).map((one) => one.at),
    ['source.topic', 'to:took', 'to:Bad Name', 'field:2', 'name', ''],
  );
});
