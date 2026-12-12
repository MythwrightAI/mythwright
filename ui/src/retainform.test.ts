import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { newRetention } from './fills.ts';
import { RETAIN_DELETES, isRetention, retainFormOf, retainPlaced, writeRetainForm } from './retainform.ts';

const SAMPLES = `# The builds' last month.
name = "Samples"

[retain]
table = "build-samples"
days = 30
field = "date" # the day it ran
when = "at 03:00 Europe/Zagreb"
`;

test('a retention contract is told apart from one that fills a table by its [retain]', () => {
  assert.ok(isRetention(SAMPLES));
  assert.ok(isRetention(newRetention('builds')));
  assert.ok(!isRetention('name = "Builds"\nfills = "builds"\n\n[source]\nkind = "event"\n'));
});

test('a retention contract is read into its form and written back the same bytes where nothing changed', () => {
  const { doc, form } = retainFormOf(SAMPLES);
  assert.deepEqual(form, { name: 'Samples', table: 'build-samples', days: '30', field: 'date', when: 'at 03:00 Europe/Zagreb', deletes: 'trash' });
  assert.equal(writeRetainForm(doc, form, structuredClone(form)), SAMPLES);
});

test('what the form changes is written over the text, every other line kept, and a field left out is taken out', () => {
  const { doc, form } = retainFormOf(SAMPLES);
  const now = { ...form, days: '7', when: 'every 6h', deletes: 'forever', field: '' };
  const text = writeRetainForm(doc, form, now);
  assert.ok(text.startsWith("# The builds' last month.\nname = \"Samples\""), text);
  assert.ok(text.includes('days = 7\n') && text.includes('when = "every 6h"') && text.includes('deletes = "forever"'), text);
  assert.ok(!text.includes('field ='), text);
  assert.deepEqual(retainFormOf(text).form, now);
  // Days that are no whole number are written as typed, for the daemon to refuse in a sentence.
  assert.ok(writeRetainForm(doc, form, { ...form, days: 'a month' }).includes('days = "a month"'));
});

test('a new retention begins with a table\'s last 30 days, kept each night, to the Trash', () => {
  assert.deepEqual(retainFormOf(newRetention('builds')).form, { name: 'builds, last 30 days', table: 'builds', days: '30', field: '', when: 'at 03:00 UTC', deletes: 'trash' });
});

test('the words the form offers are those the daemon takes', () => {
  const rust = readFileSync(new URL('../../crates/typed/src/contract/retained.rs', import.meta.url), 'utf8');
  assert.ok(rust.includes(`pub const DELETES: [&str; 2] = [${RETAIN_DELETES.map((one) => JSON.stringify(one)).join(', ')}];`));
});

test('each sentence the daemon refused a retention with is put at the part of the form it names', () => {
  const message =
    '`[retain] days` is how many days of rows the table keeps, from 1 to 3650: `days = 30`; `builds` has no field `day` to age its rows by: name a date field of it; `fills` holds what the factory itself reads (its fill); `[retain] when` is `watch`; `name` is 80 characters at most; something else';
  assert.deepEqual(
    retainPlaced(message).map((one) => one.at),
    ['retain.days', 'retain.field', 'retain.table', 'retain.when', 'name', ''],
  );
});
