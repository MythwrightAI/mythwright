import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parsed, press, registers, said, vimKeyOf, vimState } from './vim.ts';
import type { Vim } from './vim.ts';
import { heldText, TextBuffer } from './vimbuffer.ts';
import { moved, objectOf, searched, spanned } from './vimtext.ts';
import type { Motion, Pos } from './vimtext.ts';

/** Keys as written in a case: letters as they are, and `<esc>`, `<cr>`, `<bs>`, `<C-r>`, `<C-d>`, `<C-u>`, `<del>` by name. */
function keysOf(written: string): string[] {
  const names: Record<string, string> = { esc: 'escape', cr: 'enter', bs: 'backspace', del: 'delete', 'C-r': 'ctrl+r', 'C-d': 'ctrl+d', 'C-u': 'ctrl+u', 'C-[': 'ctrl+[', left: 'left', right: 'right', up: 'up', down: 'down', tab: 'tab' };
  const keys: string[] = [];
  for (let at = 0; at < written.length; at++) {
    const close = written[at] === '<' ? written.indexOf('>', at) : -1;
    const name = close > 0 ? names[written.slice(at + 1, close)] : undefined;
    if (name) {
      keys.push(name);
      at = close;
    } else keys.push(written[at]!);
  }
  return keys;
}

/** Text with the cursor where `|` is; Visual mode's choice between `[` and `]`. */
function marked(text: string, anchor: number, head: number): string {
  if (anchor === head) return `${text.slice(0, head)}|${text.slice(head)}`;
  const [from, to] = [Math.min(anchor, head), Math.max(anchor, head)];
  return `${text.slice(0, from)}[${text.slice(from, to)}]${text.slice(to)}`;
}

/** Plays `keys` on `start` (`|` the cursor) as a box would with Vim on: a key Vim leaves in Insert mode is typed. */
function played(start: string, keys: string, vim: Vim = vimState(), held = registers()) {
  const at = start.indexOf('|');
  const store = heldText(start.replace('|', ''), at);
  const buffer = new TextBuffer(store, { half: () => 2 });
  for (const key of keysOf(keys)) {
    const took = press(vim, key, buffer, held);
    if (!took && vim.mode === 'insert') buffer.type(key === 'enter' ? '\n' : key === 'backspace' ? '\b' : key);
  }
  const now = store.now();
  return { text: marked(now.text, now.anchor, now.head), vim };
}

const CASES: [string, string, string, string][] = [
  // [what is true, the text before, the keys, the text after]
  ['h and l move along the line and stop at its ends', 'a|bc', 'lll', 'ab|c'],
  ['h stops at the start', 'ab|c', 'hhhh', '|abc'],
  ['j and k keep to the column over a shorter line', 'abc|def\nx\nabcdef', 'jj', 'abcdef\nx\nabc|def'],
  ['a count moves that many lines', 'a|\nb\nc\nd', '3j', 'a\nb\nc\n|d'],
  ['w goes to the next word, over signs', '|one, two', 'w', 'one|, two'],
  ['W goes over signs', '|one, two', 'W', 'one, |two'],
  ['w goes on to the next line', 'one |two\nthree', 'w', 'one two\n|three'],
  ['b goes back to the start of a word', 'one tw|o', 'b', 'one |two'],
  ['e goes to the end of a word', '|one two', 'e', 'on|e two'],
  ['e at the end of a word goes to the end of the next', 'on|e two', 'e', 'one tw|o'],
  ['0 ^ and $', '  a|bc', '0', '|  abc'],
  ['^ goes to the first letter that is no space', '|  abc', '^', '  |abc'],
  ['$ goes to the last letter', '|abc', '$', 'ab|c'],
  ['gg and G go to the first and last line', 'a\nb|\nc', 'G', 'a\nb\n|c'],
  ['a count before G goes to that line', 'a\nb\n|c', '2G', 'a\n|b\nc'],
  ['gg goes to the first line', 'a\nb\n|c', 'gg', '|a\nb\nc'],
  ['} goes to the next empty line', '|a\nb\n\nc', '}', 'a\nb\n|\nc'],
  ['{ goes back to the empty line before', 'a\n\nb\n|c', '{', 'a\n|\nb\nc'],
  ['Ctrl and D go down half a screen', '|a\nb\nc\nd', '<C-d>', 'a\nb\n|c\nd'],
  ['f finds a letter on the line, and ; finds it again', '|a-b-c', 'f-;', 'a-b|-c'],
  ['t stops before it', '|abc', 'tc', 'a|bc'],
  ['dw deletes a word and the space after it', '|one two', 'dw', '|two'],
  ['dw on the last word leaves the line break', 'one |two\nthree', 'dw', 'one| \nthree'],
  ['a count deletes that many words', '|a b c d', '2dw', '|c d'],
  ['d3w is the same as 3dw', '|a b c d', 'd3w', '|d'],
  ['de deletes to the end of the word', '|one two', 'de', '| two'],
  ['d$ and D delete to the end of the line', 'ab|cd', 'D', 'a|b'],
  ['dd deletes the line', 'a\n|b\nc', 'dd', 'a\n|c'],
  ['2dd deletes two lines', '|a\nb\nc', '2dd', '|c'],
  ['dd on the last line goes up to the line before', 'a\n|b', 'dd', '|a'],
  ['dj deletes this line and the next', '|a\nb\nc', 'dj', '|c'],
  ['x deletes the letter under the cursor', 'a|bc', 'x', 'a|c'],
  ['3x deletes three', '|abcd', '3x', '|d'],
  ['X deletes the letter before', 'ab|c', 'X', 'a|c'],
  ['ciw changes the word the cursor is in', 'one t|wo three', 'ciwsix<esc>', 'one si|x three'],
  ['cw changes to the end of the word only', '|one two', 'cwsix<esc>', 'si|x two'],
  ['caw takes the space after the word too', 'one |two three', 'caw<esc>', 'one| three'],
  ['ci( changes what is between brackets', 'f(a, |b)', 'ci(x<esc>', 'f(|x)'],
  ['di" deletes what is between quotes', 'say "hel|lo" now', 'di"', 'say "|" now'],
  ['cc changes the whole line and keeps it', 'a\n|bc\nd', 'ccx<esc>', 'a\n|x\nd'],
  ['C changes to the end of the line', 'ab|cd', 'Cx<esc>', 'ab|x'],
  ['s changes the letter under the cursor', 'a|bc', 'sx<esc>', 'a|xc'],
  ['yy and p put a copy of the line below', '|a\nb', 'yyp', 'a\n|a\nb'],
  ['yy and P put it above', 'a\n|b', 'yyP', 'a\n|b\nb'],
  ['yw and P put the word before the cursor', '|ab cd', 'ywP', 'ab| ab cd'],
  ['p after x puts the letter after the cursor', '|ab', 'xp', 'b|a'],
  ['a register named holds its own', '|one\ntwo', '"ayyjdd"ap', 'one\n|one'],
  ['u undoes the last change and Ctrl and R does it again', '|one two', 'dwu', '|one two'],
  ['Ctrl and R redoes what was undone', '|one two', 'dwu<C-r>', '|two'],
  ['u undoes a change with what was typed in it as one', 'one t|wo', 'ciwsix<esc>u', 'one |two'],
  ['. does the last change again', '|a b c', 'dw.', '|c'],
  ['. does a change with what was typed again', '|a b c', 'cwx<esc>w.', 'x |x c'],
  ['. with a count does it that many times', '|abcdef', 'x3.', '|ef'],
  ['i writes before the cursor', 'a|c', 'ib<esc>', 'a|bc'],
  ['a writes after it', '|ac', 'ab<esc>', 'a|bc'],
  ['I writes at the first letter', '  a|b', 'Ix<esc>', '  |xab'],
  ['A writes at the end', '|ab', 'Ac<esc>', 'ab|c'],
  ['o opens a line below', '|a\nb', 'ox<esc>', 'a\n|x\nb'],
  ['O opens a line above', 'a\n|b', 'Ox<esc>', 'a\n|x\nb'],
  ['Escape goes back one letter', 'ab|', 'a<esc>', 'a|b'],
  ['Backspace in Insert mode takes back what was typed', '|a', 'ixy<bs><esc>', '|xa'],
  ['v and l choose letters', 'a|bcd', 'vll', 'a[bcd]'],
  ['v and h choose back', 'abc|d', 'vhh', 'a[bcd]'],
  ['v then d deletes what was chosen', 'a|bcd', 'vld', 'a|d'],
  ['v then c changes it', 'a|bcd', 'vlcx<esc>', 'a|xd'],
  ['v then y yanks it and P puts it', 'a|bcd', 'vly$p', 'abcdb|c'],
  ['V chooses whole lines', 'a\n|b\nc', 'Vj', 'a\n[b\nc]'],
  ['V then d deletes them', 'a\n|b\nc', 'Vjd', '|a'],
  ['o in Visual mode goes to the other end', 'ab|cde', 'vlohd', 'a|e'],
  ['viw chooses the word', 'one t|wo three', 'viw', 'one [two] three'],
  ['Escape leaves Visual mode', 'a|bcd', 'vl<esc>', 'ab|cd'],
  ['/ finds forward and n finds the next', '|a x b x c x', '/x<cr>n', 'a x b |x c x'],
  ['? finds back and N goes the other way', 'a x |b x c', '?x<cr>N', 'a x b |x c'],
  ['a search goes round past the end', 'x a |b', '/x<cr>', '|x a b'],
  ['J joins the next line with a space', '|a\n  b', 'J', 'a| b'],
  ['r replaces the letter', '|abc', 'rx', '|xbc'],
  ['~ turns the case', '|ab', '~~', 'A|B'],
  ['an unknown key in Normal mode writes nothing', '|ab', 'zq', '|ab'],
  ['Escape in Normal mode puts away a command half typed', '|ab', 'd<esc>x', '|b'],
];

test('each key and command of Vim does in its mode what Vim does, case for case', () => {
  const wrong = CASES.filter(([, start, keys, after]) => played(start, keys).text !== after).map(([what, start, keys, after]) => `${what}: ${JSON.stringify(start)} ${keys} came to ${JSON.stringify(played(start, keys).text)}, not ${JSON.stringify(after)}`);
  assert.deepEqual(wrong, []);
});

test('a key Vim does not take is left to the box and the keymap', () => {
  const vim = vimState();
  const buffer = new TextBuffer(heldText('ab'));
  const held = registers();
  assert.equal(press(vim, 'escape', buffer, held), false, 'Escape in Normal mode with nothing waiting, which closes what is over the page');
  assert.equal(press(vim, 'i', buffer, held), true);
  assert.equal(press(vim, 'x', buffer, held), false, 'a letter in Insert mode is the box\'s');
  assert.equal(press(vim, 'escape', buffer, held), true, 'Escape in Insert mode is Vim\'s, and closes nothing');
  const sends = new TextBuffer(heldText('ab'), { ownEnter: true });
  assert.equal(press(vimState(), 'enter', sends, held), false, 'Enter is the composer\'s, which sends');
});

test('keys are what they type, a few named, and Ctrl only with Vim\'s own letters', () => {
  const key = (key: string, more: object = {}) => vimKeyOf({ key, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...more });
  assert.equal(key('G', { shiftKey: true }), 'G');
  assert.equal(key('$', { shiftKey: true }), '$');
  assert.equal(key('Escape'), 'escape');
  assert.equal(key('ArrowLeft', { shiftKey: true }), null, 'Shift and an arrow chooses as it does');
  assert.equal(key('r', { ctrlKey: true }), 'ctrl+r');
  assert.equal(key('b', { ctrlKey: true }), null, 'Ctrl and B is Bold, not Vim\'s');
  assert.equal(key('J', { ctrlKey: true, shiftKey: true }), null, 'Ctrl, Shift and J move the page');
  assert.equal(key('k', { metaKey: true }), null);
});

test('keys come to a command, wait for more, or are none', () => {
  assert.equal(parsed(['d'], false), 'more');
  assert.equal(parsed(['d', '2'], false), 'more');
  assert.deepEqual(parsed(['2', 'd', '3', 'w'], false), { register: '"', count: 6, operator: 'd', motion: { key: 'w' } });
  assert.deepEqual(parsed(['"', 'a', 'y', 'y'], false), { register: 'a', count: 0, operator: 'y', lines: true });
  assert.deepEqual(parsed(['c', 'i', 'w'], false), { register: '"', count: 0, operator: 'c', object: { inner: true, what: 'w' } });
  assert.deepEqual(parsed(['g', 'g'], false), { register: '"', count: 0, motion: { key: 'gg' } });
  assert.equal(parsed(['g', 'q'], false), null);
  assert.deepEqual(parsed(['0'], false), { register: '"', count: 0, motion: { key: '0' } }, '0 alone is the start of the line');
  assert.deepEqual(parsed(['1', '0', 'j'], false), { register: '"', count: 10, motion: { key: 'j' } });
  assert.deepEqual(parsed(['d'], true), { register: '"', count: 0, action: 'd' }, 'an operator in Visual mode acts at once');
  assert.deepEqual(parsed(['f', 'x'], false), { register: '"', count: 0, motion: { key: 'f', char: 'x' } });
});

test('the status line says the mode and what is typed of a command or a search', () => {
  const vim = vimState();
  assert.deepEqual(said(vim), { mode: 'NORMAL', keys: '' });
  played('|ab', '2d', vim);
  assert.deepEqual(said(vim), { mode: 'NORMAL', keys: '2d' });
  const searching = played('|ab', '/a', vimState()).vim;
  assert.deepEqual(said(searching), { mode: 'NORMAL', keys: '/a' });
  assert.deepEqual(said(played('|ab', 'V', vimState()).vim), { mode: 'VISUAL LINE', keys: '' });
});

test('words chosen by other means are taken up as Visual mode, and put away as Normal', () => {
  const store = heldText('abcd');
  const buffer = new TextBuffer(store);
  const vim = vimState();
  store.select(1, 3);
  press(vim, 'l', buffer, registers());
  assert.equal(vim.mode, 'visual');
  assert.equal(marked(store.now().text, store.now().anchor, store.now().head), 'a[bcd]');
  store.select(0, 0);
  press(vim, 'l', buffer, registers());
  assert.equal(vim.mode, 'normal');
});

const at = (line: number, col: number): Pos => ({ line, col });

test('what a motion covers given to an operator: up to it, it too, or whole lines', () => {
  const lines = ['one two', 'three'];
  assert.deepEqual(spanned(lines, at(0, 4), at(1, 0), 'exclusive'), { from: at(0, 4), to: at(0, 7), linewise: false }, 'not past the line it began on');
  assert.deepEqual(spanned(lines, at(0, 0), at(0, 2), 'inclusive'), { from: at(0, 0), to: at(0, 3), linewise: false });
  assert.deepEqual(spanned(lines, at(1, 2), at(0, 1), 'linewise'), { from: at(0, 0), to: at(1, 5), linewise: true });
});

test('a page\'s blocks are paragraphs each: } goes to the end of this one, then of the next', () => {
  const context = { lines: ['one', 'two'], want: 0, blocks: true, found: null, half: 1 };
  const go = (from: Pos, motion: Motion) => moved(context, from, motion, 1)?.to;
  assert.deepEqual(go(at(0, 1), { key: '}' }), at(0, 3));
  assert.deepEqual(go(at(0, 3), { key: '}' }), at(1, 3));
  assert.deepEqual(go(at(1, 0), { key: '{' }), at(0, 0));
});

test('text objects and searches on a line', () => {
  assert.deepEqual(objectOf(['a [b c] d'], at(0, 4), true, '['), { from: at(0, 3), to: at(0, 6), linewise: false });
  assert.deepEqual(objectOf(['a [b c] d'], at(0, 4), false, ']'), { from: at(0, 2), to: at(0, 7), linewise: false });
  assert.equal(objectOf(['no brackets'], at(0, 1), true, '('), null);
  assert.deepEqual(searched(['ab', 'cab'], at(0, 0), 'ab', true), at(1, 1));
  assert.deepEqual(searched(['ab', 'cab'], at(1, 1), 'ab', false), at(0, 0));
  assert.equal(searched(['ab'], at(0, 0), 'zz', true), null);
});
