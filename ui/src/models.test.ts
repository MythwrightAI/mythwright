import assert from 'node:assert/strict';
import { test } from 'node:test';
import { choices, offered, shortened, SHOWN } from './models.ts';

const listed = [
  { id: 'default', label: 'Default (recommended)', note: 'The big one', default: true },
  { id: 'big', label: 'Big', note: 'For hard work', default: false },
  { id: 'small', label: 'Small', note: 'For quick answers', default: false },
];

test('a usual one that names no model is the line that names none, called only Default', () => {
  assert.deepEqual(choices(listed), [
    { value: '', label: 'Default', note: 'The big one' },
    { value: 'big', label: 'Big', note: 'For hard work' },
    { value: 'small', label: 'Small', note: 'For quick answers' },
  ]);
});

test('a provider that marks no usual model still offers leaving it to the program', () => {
  const options = choices(listed.map((model) => ({ ...model, default: false })));
  assert.deepEqual(options[0], { value: '', label: 'Default', note: 'Whatever its program is set to use' });
  assert.equal(options.length, 4);
});

test('a provider that lists nothing offers only its own choice', () => {
  assert.deepEqual(choices([]), [{ value: '', label: 'Default', note: 'Whatever its program is set to use' }]);
});

test('a model that is not in the list is one that was typed', () => {
  assert.equal(offered(listed, 'big'), true);
  assert.equal(offered(listed, ''), true);
  assert.equal(offered(listed, 'something-newer'), false);
});

test('a line that shows a model by its name saves that model, and Default, naming none, is the last line', () => {
  const named = [
    { id: 'default', label: 'Default (recommended)', note: 'Big · the most capable, for hard work', default: true },
    { id: 'big', label: 'Big', note: 'For hard work', default: false },
    { id: 'small', label: 'Small', note: 'For quick answers', default: false },
  ];
  assert.deepEqual(choices(named), [
    { value: 'big', label: 'Big (recommended)', note: 'For hard work' },
    { value: 'small', label: 'Small', note: 'For quick answers' },
    { value: '', label: 'Default', note: 'Whatever its program is set to use' },
  ]);
  // Each case: the list, and each line as [what it saves, what it says].
  const cases: [string, { id: string; label: string; note: string; default: boolean }[], [string, string][]][] = [
    [
      'said by its label, and marked only as the usual one where nothing says recommended',
      [
        { id: 'usual', label: 'Default (Big 2)', note: '', default: true },
        { id: 'big', label: 'Big', note: '', default: false },
        { id: 'big2', label: 'Big 2', note: 'The newer', default: false },
      ],
      [
        ['big2', 'Big 2 (default)'],
        ['big', 'Big'],
        ['', 'Default'],
      ],
    ],
    [
      'a name with a dot in it is that name, and a near one is not it',
      [
        { id: 'default', label: 'Default (recommended)', note: 'Model 5.5 · for most things', default: true },
        { id: 'm55', label: 'Model 5.5', note: '', default: false },
        { id: 'm515', label: 'Model 5x5', note: '', default: false },
      ],
      [
        ['m55', 'Model 5.5 (recommended)'],
        ['m515', 'Model 5x5'],
        ['', 'Default'],
      ],
    ],
    [
      'a usual one listed as a model of its own is that model, by its id',
      [
        { id: 'big', label: 'Big', note: 'For hard work', default: true },
        { id: 'small', label: 'Small', note: 'For quick answers', default: false },
      ],
      [
        ['big', 'Big'],
        ['small', 'Small'],
        ['', 'Default'],
      ],
    ],
    [
      'a model listed with no name is said by its id',
      [
        { id: 'big', label: '', note: '', default: true },
        { id: 'small', label: 'Small', note: '', default: false },
      ],
      [
        ['big', 'big'],
        ['small', 'Small'],
        ['', 'Default'],
      ],
    ],
  ];
  for (const [what, models, lines] of cases) {
    assert.deepEqual(
      choices(models).map((one) => [one.value, one.label]),
      lines,
      what,
    );
  }
  // An agent given the named model, or none, finds its line chosen again.
  assert.equal(offered(named, 'big'), true);
  assert.equal(offered(named, ''), true);
  assert.equal(offered(named, 'default'), false);
});

test('a long list shows five lines and See more, keeping the one chosen in sight', () => {
  const lines = ['a', 'b', 'c', 'd', 'e', 'f', 'g', ''].map((value) => ({ value }));
  const values = (shown: { value: string }[]) => shown.map((one) => one.value).join(' ');
  // Each case: what is chosen, whether the rest was asked for, what is shown and whether See more is.
  const cases: [string, boolean, string, boolean][] = [
    ['a', false, 'a b c d e', true],
    ['e', false, 'a b c d e', true],
    ['g', false, 'a b c d e g', true],
    ['', false, 'a b c d e ', true],
    ['typed-one', false, 'a b c d e', true],
    ['a', true, 'a b c d e f g ', false],
  ];
  for (const [current, whole, shown, more] of cases) {
    const got = shortened(lines, current, whole);
    assert.equal(values(got.shown), shown, `${current} ${whole}`);
    assert.equal(got.more, more, `${current} ${whole}`);
  }
  // Five or fewer show whole.
  assert.equal(SHOWN, 5);
  assert.deepEqual(shortened(lines.slice(0, 5), 'a', false), { shown: lines.slice(0, 5), more: false });
  assert.deepEqual(shortened(lines.slice(0, 6), 'a', false).more, true);
});
