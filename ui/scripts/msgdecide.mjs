// A question asked in a channel's message, answered where it is said (card
// 1372): a `decide` block of a message drawn as its choices to press, in any
// channel, as a page's are.
//
//   DAEMON=../target/debug/factory node scripts/msgdecide.mjs [out-dir]
//
// Ada owns the factory and made the channel interview, with scout, an agent
// from outside, in it. scout asks two questions in one message from its
// terminal: which store (one choice) and which panels (`many: yes`). Ada sees
// both drawn as their choices on the message, nothing chosen. She presses A
// database: it is marked, her name beside it; she changes it to Files on disk,
// and History says two answers. On the panels she presses Outline and then
// Timeline, both marked, and Outline off again; the last one left cannot be
// taken off. She answers the first in her own words too. scout is told in its
// inbox, and its terminal reads every answer; nothing of the message's words
// changed. Read again, every answer is as she left it. scout's own answer of a
// question for people is refused. In a second message scout asks one more
// in the tab Vote of a tabs block: Ada opens the tab and presses Yes there,
// and it is kept as any other. At a phone's width the choices are inside the
// screen and nothing stands over anything. Judged by what the page shows, never
// by a longer wait. The environment variables are those of walkthrough.mjs
// (`SCHEME`, `LOOK`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'msgdecide-data');
const home = join(out, 'msgdecide-home');
const outside = join(out, 'msgdecide-home-scout');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

const BODY = [
  'Two questions before I scaffold the editor.',
  '',
  'Which store should it keep its files in?',
  '',
  '```decide',
  'name: store',
  'Files on disk | A database',
  '```',
  '',
  'Which panels should it open with?',
  '',
  '```decide',
  'name: panels',
  'Outline | Inspector | Timeline',
  'many: yes',
  '```',
].join('\n');

await mkdir(out, { recursive: true });
for (const dir of [data, home, outside]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, outside]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const env = as(home);
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
/** The agent's own command line, from a home of its own. */
const scout = (...args) => run(binary, ['--as', 'scout', ...args, '--url', url], { cwd: repo, env: as(outside) });
/** A command of the agent's own home handed `said` on standard input. */
const handed = (said, ...args) =>
  new Promise((done) => {
    const child = spawn(binary, [...args, '--url', url], { cwd: repo, env: as(outside), stdio: ['pipe', 'pipe', 'pipe'] });
    let printed = '';
    for (const stream of [child.stdout, child.stderr]) stream.on('data', (chunk) => (printed += chunk));
    child.on('close', (code) => done({ ok: code === 0, said: printed }));
    child.stdin.end(`${said}\n`);
  });
const WORDS = 'SQLite in one file, please.';
const TABBED = [
  'One more, in its tab.',
  '',
  '````tabs',
  '## Notes',
  'Nothing to choose here.',
  '## Vote',
  'Ship the first build on Friday?',
  '',
  '```decide',
  'Yes | No',
  '```',
  '````',
].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const invited = (await cli('agent', 'invite', 'scout', '--template', 'helper')).stdout;
  const invitation = invited.split('\n').find((line) => line.trim().startsWith('enrol_'))?.trim();
  const joined = await handed(invitation, 'agent', 'join');
  if (!joined.ok) throw new Error(`expected the agent to join, got ${joined.said}`);
  await cli('channel', 'create', 'interview');
  await cli('channel', 'add', 'interview', 'scout');
  const posted = JSON.parse((await scout('post', 'interview', BODY, '--json')).stdout);
  const message = posted.id ?? posted.message?.id;
  if (!message) throw new Error(`expected the message's id, got ${JSON.stringify(posted)}`);
  const channel = posted.channel ?? posted.message?.channel;
  const second = JSON.parse((await scout('post', 'interview', TABBED, '--json')).stdout);
  const tabbed = second.id ?? second.message?.id;

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await shown(page.locator('.rail'), 'the client, signed in');

  const said = page.locator('.message', { hasText: 'Two questions before I scaffold' });
  const store = said.locator('.decide[data-block="store"]');
  const panels = said.locator('.decide[data-block="panels"]');
  const radio = (words) => store.getByRole('radio', { name: words, exact: true });
  const box = (words) => panels.getByRole('checkbox', { name: words, exact: true });
  const marked = async (block, wanted, what) => {
    const want = wanted.join(' | ');
    await shown(block.and(page.locator(`[data-chosen="${want}"]`)), `${what}: ${want || 'nothing'} chosen`);
  };

  // ── The message draws each question as its choices to press ─────────────
  await page.goto(`${url}/channels/${encodeURIComponent(channel)}`);
  await shown(store, 'the question of one choice drawn on the message');
  await shown(panels, 'the question of several drawn on the message');
  expect('nothing chosen yet', (await said.locator('.decide [aria-checked="true"]').count()) === 0);
  expect('the panels taken as several', (await panels.getAttribute('data-many')) === 'yes');
  await shown(panels.locator('.decide-many', { hasText: 'One or more' }), 'the panels saying one or more may be chosen');
  expect('the store saying nothing of several', (await store.locator('.decide-many').count()) === 0);
  await page.screenshot({ path: `${out}/msgdecide-01-asked${looked}.png` });

  // ── One choice, changed: the earlier answer kept in its history ─────────
  await radio('A database').click();
  await marked(store, ['A database'], 'the store');
  await shown(store.locator('.decide-said', { hasText: 'Ada' }), 'who chose it, beside it');
  await radio('Files on disk').click();
  await marked(store, ['Files on disk'], 'the store, changed');
  await shown(store.getByRole('button', { name: 'History (2)' }), 'History of two answers');
  await store.getByRole('button', { name: 'History (2)' }).click();
  await shown(store.locator('.decide-history li', { hasText: 'Ada chose A database' }), 'the first answer in its history');

  // ── Several: each pressed on and off, the last one left kept ────────────
  await box('Outline').click();
  await marked(panels, ['Outline'], 'the panels');
  expect('the one left cannot be taken off', await box('Outline').isDisabled());
  await box('Timeline').click();
  await marked(panels, ['Outline', 'Timeline'], 'the panels');
  await box('Outline').click();
  await marked(panels, ['Timeline'], 'the panels, Outline off');

  // ── Words of her own under the store ────────────────────────────────────
  await store.getByRole('button', { name: 'Comment', exact: true }).click();
  const words = store.getByRole('textbox', { name: 'Comment' });
  await shown(words, 'the box for her own words, open');
  await words.fill(WORDS);
  await store.locator('.decide-comment').getByRole('button', { name: 'Comment', exact: true }).click();
  await shown(store.locator('.decide-comments li', { hasText: WORDS }), 'her words said under the choices');
  await page.screenshot({ path: `${out}/msgdecide-02-answered${looked}.png` });

  // ── A question in a tab of a tabs block, pressed in its tab ────────────
  const inTabs = page.locator('.message', { hasText: 'One more, in its tab.' });
  await shown(inTabs.locator('[role="tab"][data-tab="Vote"]'), 'the tabs block drawn on the second message');
  await inTabs.locator('[role="tab"][data-tab="Vote"]').click();
  const friday = inTabs.locator('.tabs-panel:not([hidden]) .decide[data-block="ship-the-first-build-on-friday"]');
  await shown(friday, 'the question in the tab Vote known by its id as the daemon read it');
  await friday.getByRole('radio', { name: 'Yes', exact: true }).click();
  await marked(friday, ['Yes'], 'the question in the tab');
  await shown(friday.locator('.decide-said', { hasText: 'Ada' }), 'who chose it in the tab, beside it');
  const inTab = (await scout('decide', tabbed)).stdout;
  expect(`the daemon keeps the answer to the question in the tab: ${inTab}`, inTab.includes('[Yes] | No'));
  await page.screenshot({ path: `${out}/msgdecide-02b-tabbed${looked}.png` });

  // ── scout is told, reads every answer, and never chooses for a person ───
  const inbox = (await scout('inbox', '--all')).stdout;
  expect(`scout told of the answers: ${inbox}`, inbox.includes('Ada') && inbox.includes('#interview'));
  const read = (await scout('decide', message)).stdout;
  expect(`scout's terminal reads each answer: ${read}`, read.includes('[Files on disk]') && read.includes('[Timeline]') && read.includes(WORDS));
  const refused = await scout('decide', message, 'store', 'A database').catch((error) => error);
  expect(`scout's choice of a question for people refused: ${refused.stderr ?? refused.stdout}`, refused instanceof Error && `${refused.stderr}`.includes('an agent never answers for a person'));
  const body = JSON.parse((await cli('api', 'GET', `/api/messages/${message}/decided`)).stdout);
  expect('two questions read', body.blocks?.length === 2);
  const listed = JSON.parse((await cli('read', 'interview', '--json')).stdout);
  const kept = (listed.messages ?? listed).find((one) => one.id === message);
  expect(`the message's words untouched: ${JSON.stringify(kept?.body)}`, kept?.body === BODY);

  // ── Read again: every answer as she left it ─────────────────────────────
  await page.reload();
  await shown(store, 'the store after reading again');
  await marked(store, ['Files on disk'], 'the store, read again');
  await marked(panels, ['Timeline'], 'the panels, read again');
  await shown(store.locator('.decide-comments li', { hasText: WORDS }), 'her words after reading again');
  await inTabs.locator('[role="tab"][data-tab="Vote"]').click();
  await marked(friday, ['Yes'], 'the question in the tab, read again');
  const wide = await pageCrowded(page, '.message .decide');
  expect(`nothing of a question over anything else: ${wide.join('; ')}`, wide.length === 0);

  // ── At a phone's width ──────────────────────────────────────────────────
  await page.setViewportSize({ width: 390, height: 800 });
  await page.reload();
  await shown(panels, "the panels at a phone's width");
  await panels.scrollIntoViewIfNeeded();
  const missed = await said.locator('.decide-choices > button').evaluateAll((all) =>
    all.flatMap((one) => {
      const box = one.getBoundingClientRect();
      const met = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      const inside = box.left >= 0 && box.right <= window.innerWidth;
      return inside && one.contains(met) ? [] : [`${one.textContent} at ${box.left}..${box.right} under ${met?.className ?? 'nothing'}`];
    }),
  );
  expect(`every choice in the screen and reached by a finger at a phone's width: ${missed.join('; ')}`, missed.length === 0);
  const narrow = await pageCrowded(page, '.message .decide');
  expect(`nothing of a question over anything else at a phone's width: ${narrow.join('; ')}`, narrow.length === 0);
  await page.screenshot({ path: `${out}/msgdecide-03-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/msgdecide-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, outside]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`msgdecide: all good; pictures in ${out}`);
