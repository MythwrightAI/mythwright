// A page's questions answered where they are written (card 1237): each
// `decide` block of a page drawn as its choices, one segmented control.
//
//   DAEMON=../target/debug/factory node scripts/decide.mjs [out-dir]
//
// Ada owns the factory and made a page, Plans, of two questions, each with a
// `decide` block under it. Its page draws both as their choices, nothing
// chosen. She chooses Yes on the first: it is marked, with her name beside
// it; she changes it to No, and History says two answers. On the second she
// comments, and the comment is said under it; she chooses there by the
// keyboard alone. The page is read again: every answer is as she left it,
// and the page's words are as they were written (the answers are kept beside
// it). scout, an agent from outside, replies under the second question from
// its terminal with a comment and no choice (card 1290): the reply comes into
// Ada's editor as it is said, under the question with the comments, marked an
// agent's, her answer as she left it, and History says scout replied; read by
// somebody who may only read, the reply is there the same. At a phone's width
// the choices take the row, the reply is inside the screen, and nothing stands
// over anything. A third question of twelve choices is a grid of three
// columns, chosen by its keys and moved in by the arrows (card 1377).
// Judged by what the page shows, never by a longer wait. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`).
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
const data = join(out, 'decide-data');
const home = join(out, 'decide-home');
const outside = join(out, 'decide-home-scout');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

const BODY = [
  'Two questions for this week.',
  '',
  '1. Ship it on Friday?',
  '',
  '```decide',
  'Yes | No',
  '```',
  '',
  '2. Should a change to a blueprint restart what runs on it?',
  '',
  '```decide',
  'name: restart',
  'Make the change | Restarting is fine',
  '```',
  '',
  '3. Which feature first?',
  '',
  '```decide',
  'Layers | Undo | Export | Themes | Grid | Snap | Zoom | Rulers | Guides | Comments | History | Search',
  '```',
  '',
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
const REPLY = 'Restart it: what runs picks the change up at once.';

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Plans', '--body', BODY);
  const invited = (await cli('agent', 'invite', 'scout', '--template', 'helper')).stdout;
  const invitation = invited.split('\n').find((line) => line.trim().startsWith('enrol_'))?.trim();
  const joined = await handed(invitation, 'agent', 'join');
  if (!joined.ok) throw new Error(`expected the agent to join, got ${joined.said}`);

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

  const first = page.locator('.decide[data-block="ship-it-on-friday"]');
  const second = page.locator('.decide[data-block="restart"]');
  const choice = (block, words) => block.getByRole('radio', { name: words, exact: true });
  const chosen = (block, words) => shown(block.locator('[role="radio"][aria-checked="true"]', { hasText: words }), `${words} chosen`);

  // ── The page draws each question's block as its choices ─────────────────
  await page.goto(`${url}/page/Plans`);
  await shown(first, 'the first question drawn as its choices');
  await shown(second, 'the second question drawn as its choices, known by its name');
  expect('nothing chosen yet', (await page.locator('.decide [aria-checked="true"]').count()) === 0);
  for (const words of ['Yes', 'No']) await shown(choice(first, words), `the choice ${words}`);
  await page.screenshot({ path: `${out}/decide-01-asked${looked}.png` });

  // ── Chosen, then changed: the earlier answer is kept in its history ─────
  await choice(first, 'Yes').click();
  await chosen(first, 'Yes');
  await shown(first.locator('.decide-said', { hasText: 'Ada' }), 'who chose it, beside it');
  await choice(first, 'No').click();
  await chosen(first, 'No');
  expect('one choice marked', (await first.locator('[aria-checked="true"]').count()) === 1);
  await shown(first.getByRole('button', { name: 'History (2)' }), 'History of two answers');
  await first.getByRole('button', { name: 'History (2)' }).click();
  await shown(first.locator('.decide-history li', { hasText: 'Ada chose Yes' }), 'the first answer in its history');

  // ── A comment, and a choice by the keyboard alone ───────────────────────
  await second.getByRole('button', { name: 'Comment', exact: true }).click();
  const box = second.getByRole('textbox', { name: 'Comment' });
  await shown(box, 'the comment box, open');
  expect('the comment box takes the keyboard', await box.evaluate((el) => el === document.activeElement));
  await box.fill('After the freeze, please.');
  await second.locator('.decide-comment').getByRole('button', { name: 'Comment', exact: true }).click();
  await shown(second.locator('.decide-comments li', { hasText: 'After the freeze, please.' }), 'the comment said under the choices');
  await choice(second, 'Restarting is fine').focus();
  await page.keyboard.press('Space');
  await chosen(second, 'Restarting is fine');
  await page.screenshot({ path: `${out}/decide-02-answered${looked}.png` });

  // ── Twelve choices are a grid: three columns, keyed 1 to 9 and 0, the arrows moving among them (card 1377) ──
  const third = page.locator('.decide[data-block="which-feature-first"]');
  const grid = third.locator('.decide-grid');
  await shown(grid, 'twelve choices drawn as a grid');
  const columns = await grid.evaluate((one) => getComputedStyle(one).gridTemplateColumns.split(' ').filter(Boolean).length);
  expect(`three columns of twelve choices, not ${columns}`, columns === 3);
  const cells = await third.locator('[role="radio"]').evaluateAll((all) => all.map((one) => one.getBoundingClientRect()).map((box) => ({ x: Math.round(box.x), y: Math.round(box.y) })));
  expect(`rows of three: ${JSON.stringify(cells.slice(0, 4))}`, cells[1].y === cells[0].y && cells[3].x === cells[0].x && cells[3].y > cells[0].y);
  await shown(choice(third, 'Grid').locator('.decide-key', { hasText: '5' }), 'the fifth choice keyed 5');
  await choice(third, 'Layers').focus();
  await page.keyboard.press('5');
  await chosen(third, 'Grid');
  const focused = async (words) => shown(third.locator('[role="radio"]:focus', { hasText: words }), `${words} with the keyboard`);
  await focused('Grid');
  await page.keyboard.press('ArrowDown');
  await focused('Rulers');
  await page.keyboard.press('ArrowRight');
  await focused('Guides');
  await page.keyboard.press('0');
  await chosen(third, 'Comments');
  expect('one choice of the grid marked', (await third.locator('[aria-checked="true"]').count()) === 1);
  await page.screenshot({ path: `${out}/decide-07-grid${looked}.png` });

  // ── Read again: every answer as it was left, the page's words as written ─
  await page.reload();
  await shown(first, 'the first question after reading again');
  await chosen(first, 'No');
  await chosen(second, 'Restarting is fine');
  await shown(second.locator('.decide-comments li', { hasText: 'After the freeze, please.' }), 'the comment after reading again');
  const read = JSON.parse((await cli('page', 'show', 'Plans', '--json')).stdout);
  expect(`the page's words untouched by the answers: ${JSON.stringify(read.page?.data?.body)}`, read.page?.data?.body === BODY);
  const listed = (await cli('page', 'show', 'Plans')).stdout;
  expect(`the terminal says each answer: ${listed}`, listed.includes('Yes | [No]') && listed.includes('[Restarting is fine]'));

  // ── An agent replies under the question, and never chooses ──────────────
  const replied = second.locator('.decide-comments li[data-kind="agent"]', { hasText: REPLY });
  await scout('page', 'decide', 'Plans', 'restart', '--comment', REPLY);
  await shown(replied, "scout's reply under the question in Ada's editor, as it is said");
  await shown(replied.locator('.decide-comment-agent', { hasText: 'agent' }), 'the reply marked an agent\'s');
  await shown(replied.locator('.decide-comment-who', { hasText: 'scout' }), 'the reply said to be scout\'s');
  await chosen(second, 'Restarting is fine');
  expect('a reply is no choice', (await second.locator('[aria-checked="true"]').count()) === 1);
  await second.getByRole('button', { name: 'History (3)' }).click();
  await shown(second.locator('.decide-history li', { hasText: 'scout replied' }), 'History says scout replied');
  await page.screenshot({ path: `${out}/decide-04-replied${looked}.png` });
  const wide = await pageCrowded(page, '.decide');
  expect(`nothing of a question over anything else: ${wide.join('; ')}`, wide.length === 0);

  // ── Read by somebody who may only read: the reply is there the same ─────
  /** Ada's page opened at `width` by a browser told she holds no `records:write`, so that it is read and not written. */
  const readAt = async (viewport) => {
    const context = await browser.newContext({ viewport, colorScheme: process.env.SCHEME ?? 'dark' });
    const reader = await context.newPage();
    shownLast = reader;
    reader.on('pageerror', (err) => problems.push(err.message));
    await reader.route('**/api/me', async (route) => {
      const answer = await route.fetch();
      const me = await answer.json();
      if (!me.principal) return route.fulfill({ response: answer });
      me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read', 'themes:write']);
      await route.fulfill({ response: answer, json: me });
    });
    await reader.goto(`${url}/page/Plans`);
    await reader.getByLabel('Email').fill('ada@example.com');
    await reader.getByLabel('Password').fill('correct horse');
    await reader.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const readSecond = reader.locator('.decide[data-block="restart"]');
    await shown(readSecond, `the second question, read at ${viewport.width}`);
    expect('the page read, not written', (await reader.locator('.topic-post .ProseMirror').count()) === 0);
    await chosen(readSecond, 'Restarting is fine');
    const readReply = readSecond.locator('.decide-comments li[data-kind="agent"]', { hasText: REPLY });
    await shown(readReply.locator('.decide-comment-agent'), `scout's reply, marked an agent's, where the page is read at ${viewport.width}`);
    await readReply.scrollIntoViewIfNeeded();
    // The reply is inside the screen, and is what a finger on its words meets: nothing of the page stands over it.
    const over = await readReply.locator('p').evaluate((one) => {
      const box = one.getBoundingClientRect();
      const met = document.elementFromPoint(box.left + Math.min(box.width, 40) / 2, box.top + box.height / 2);
      return box.left >= 0 && box.right <= window.innerWidth && one.contains(met) ? null : `${box.left}..${box.right} under ${met?.className ?? 'nothing'}`;
    });
    expect(`the reply in sight where the page is read at ${viewport.width}: ${over}`, over === null);
    const crowded = await pageCrowded(reader, '.decide');
    expect(`nothing of a question over anything else where the page is read at ${viewport.width}: ${crowded.join('; ')}`, crowded.length === 0);
    return { context, reader };
  };
  for (const [viewport, name] of [
    [{ width: 1280, height: 860 }, 'decide-05-read-reply'],
    [{ width: 390, height: 800 }, 'decide-06-read-reply-phone'],
  ]) {
    const { context, reader } = await readAt(viewport);
    await reader.screenshot({ path: `${out}/${name}${looked}.png` });
    await context.close();
  }
  shownLast = page;

  // ── At a phone's width ──────────────────────────────────────────────────
  await page.setViewportSize({ width: 390, height: 800 });
  await page.goto(`${url}/page/Plans`);
  await shown(second, "the second question at a phone's width");
  await chosen(second, 'Restarting is fine');
  const phoneReply = second.locator('.decide-comments li[data-kind="agent"]', { hasText: REPLY });
  await shown(phoneReply.locator('.decide-comment-agent'), "scout's reply at a phone's width");
  const replyBox = await phoneReply.boundingBox();
  expect("the reply inside the screen at a phone's width", replyBox && replyBox.x >= 0 && replyBox.x + replyBox.width <= 390);
  const within = await second.locator('[role="radio"]').evaluateAll((all) => all.every((one) => one.getBoundingClientRect().right <= window.innerWidth));
  expect("every choice inside the screen at a phone's width", within);
  await second.scrollIntoViewIfNeeded();
  // Each choice is what a finger on its middle meets: nothing of the page stands over it.
  const missed = await second.locator('[role="radio"]').evaluateAll((all) =>
    all.flatMap((one) => {
      const box = one.getBoundingClientRect();
      const met = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      return one.contains(met) ? [] : [`${one.textContent} under ${met?.className ?? 'nothing'}`];
    }),
  );
  expect(`every choice reached by a finger at a phone's width: ${missed.join('; ')}`, missed.length === 0);
  const narrow = await pageCrowded(page, '.decide');
  expect(`nothing of a question over anything else at a phone's width: ${narrow.join('; ')}`, narrow.length === 0);
  await page.screenshot({ path: `${out}/decide-03-phone${looked}.png` });

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/decide-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, outside]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`decide: all good; pictures in ${out}`);
