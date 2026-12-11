import assert from 'node:assert/strict';
import { test } from 'node:test';
import { partsOf } from './codeblocks.ts';
import { fenced, fieldName, LAYOUT_LANGUAGES, layoutOf, layoutText, partsAt } from './layouts.ts';
import type { Layout, LayoutLanguage } from './layouts.ts';
import { read } from './prose.ts';

/** Each kind of block as a page keeps it, written as `layoutText` writes it. */
const WRITTEN: Record<LayoutLanguage, string> = {
  columns: '## Fast\nWords about it.\n---\n## Cheap\n```button\ntext: Start\nto: /pricing\n```',
  section: 'background: color.surface-raised\n## Who we are\nA few words.',
  cards: '### One\nThe first.\n---\n### Two\nThe second.\n---\n### Three',
  button: 'text: Read the guide\nto: /guide\ntone: secondary',
  gallery: '![A frog](attachment:ratt_1)\n![A toad](attachment:ratt_2 "side")',
  component: 'name: card\nvariant: Flat\ntitle: Pro',
  form: 'name: contact\ntable: leads\nurl: https://example.com/contact\nsent: Thank you: we will write back.\nfield: Email | email | required\nfield: Plan | select | Free, Pro\nfield: Message | textarea\nfield: The terms | checkbox | required\nsubmit: Send',
};

const read_ = (lang: LayoutLanguage, text: string): Layout => {
  const found = layoutOf(lang, text);
  assert.ok('layout' in found, `${lang} should read: ${'wrong' in found ? found.wrong : ''}`);
  return found.layout;
};

test('every kind of layout block reads and is written back as it was, line for line', () => {
  for (const lang of LAYOUT_LANGUAGES) {
    const layout = read_(lang, WRITTEN[lang]);
    assert.equal(layout.is, lang);
    assert.equal(layoutText(layout), WRITTEN[lang], lang);
    assert.deepEqual(read_(lang, layoutText(layout)), layout, lang);
  }
});

test('a block a page keeps is read as a block of code in its language, in four marks where it holds blocks of code', () => {
  for (const lang of LAYOUT_LANGUAGES) {
    const kept = fenced(lang, WRITTEN[lang]);
    assert.equal(kept.startsWith(lang === 'columns' ? '````columns\n' : '```' + lang + '\n'), true, lang);
    assert.deepEqual(read(`Before.\n\n${kept}\n\nAfter.`)[1], { is: 'code', text: WRITTEN[lang], lang });
    assert.deepEqual(partsOf(kept), [{ is: 'code', text: WRITTEN[lang], lang }]);
  }
});

test('columns and cards are parted at a line of three dashes, but not one inside a block of code they hold', () => {
  assert.deepEqual(partsAt('a\n---\n```\n---\n```\n---\nc'), ['a', '```\n---\n```', 'c']);
  assert.deepEqual(read_('columns', 'one\n\n---\n\ntwo'), { is: 'columns', keys: [], columns: ['one', 'two'] });
});

test('what each kind holds is what its lines say', () => {
  assert.deepEqual(read_('section', WRITTEN.section), { is: 'section', keys: [{ key: 'background', value: 'color.surface-raised' }], text: '## Who we are\nA few words.' });
  assert.deepEqual(read_('section', 'Only words.'), { is: 'section', keys: [], text: 'Only words.' });
  assert.deepEqual(read_('button', 'to: https://example.com\ntext: Go'), { is: 'button', text: 'Go', to: 'https://example.com', tone: 'primary' });
  assert.deepEqual(read_('component', WRITTEN.component), { is: 'component', name: 'card', variant: 'Flat', props: [['title', 'Pro']] });
  const form = read_('form', WRITTEN.form);
  assert.ok(form.is === 'form');
  assert.deepEqual(form.fields[1], { label: 'Plan', type: 'select', required: false, options: ['Free', 'Pro'] });
  assert.deepEqual(form.fields.map((field) => fieldName(field.label)), ['email', 'plan', 'message', 'the-terms']);
});

test('a block that cannot be read says what is wrong with it, in one sentence', () => {
  const wrong = (lang: LayoutLanguage, text: string) => {
    const found = layoutOf(lang, text);
    return 'wrong' in found ? found.wrong : null;
  };
  assert.equal(wrong('columns', 'only one'), 'Columns are two or three, each ended by a line ---: this has 1.');
  assert.equal(wrong('columns', 'a\n---\nb\n---\nc\n---\nd'), 'Columns are two or three, each ended by a line ---: this has 4.');
  assert.equal(wrong('cards', 'a\n---\n\n---\nc'), 'Card 2 says nothing.');
  assert.equal(wrong('section', 'background: color.accent'), 'A section says nothing: write what it holds under its keys.');
  assert.equal(wrong('button', 'text: Go\nto: somewhere'), 'A button leads to a route of the site, /pricing, or an https:// or mailto: address, and not somewhere.');
  assert.equal(wrong('button', 'text: Go\nto: /go\ncolour: red'), 'Line 3 says colour, which a button does not: it says text, to and tone.');
  assert.equal(wrong('gallery', 'a frog'), 'Line 1 is no picture: a gallery is a picture a line, ![what it shows](attachment:<id>).');
  assert.equal(wrong('component', 'title: Pro'), 'A component is named first: name: card.');
  assert.equal(wrong('form', 'name: contact'), 'A form needs a field at least: field: Email | email | required.');
  assert.equal(wrong('form', 'name: contact\nfield: Plan | select'), 'Line 2 is a select with nothing to choose: write its options after it, | A, B.');
  assert.equal(wrong('form', 'name: contact\nfield: Age | date'), 'Line 2: a field is one of text, email, number, tel, url, password, search, textarea, select, checkbox.');
});
