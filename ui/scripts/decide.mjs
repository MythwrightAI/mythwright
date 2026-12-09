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
// it). At a phone's width the choices take the row, and nothing stands over
// anything. Judged by what the page shows, never by a longer wait. The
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
].join('\n');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Plans', '--body', BODY);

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
  const wide = await pageCrowded(page, '.decide');
  expect(`nothing of a question over anything else: ${wide.join('; ')}`, wide.length === 0);

  // ── At a phone's width ──────────────────────────────────────────────────
  await page.setViewportSize({ width: 390, height: 800 });
  await page.goto(`${url}/page/Plans`);
  await shown(second, "the second question at a phone's width");
  await chosen(second, 'Restarting is fine');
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
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`decide: all good; pictures in ${out}`);
