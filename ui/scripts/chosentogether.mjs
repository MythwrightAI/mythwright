// What was chosen between two changes of the same line, on a page written
// with others, as a page that opens it next reads it (card 1063).
//
//   DAEMON=../target/debug/factory node scripts/chosentogether.mjs [out-dir]
//
// Ada opens an article (Chosen) and types words at the end of its first and
// third paragraphs, while her page's saves are held on their way. An agent
// saves a whole text from a terminal that changes the third paragraph
// otherwise. Her held save comes to the daemon: both changed the same line,
// nothing is written, and her page asks her to choose. She takes the agent's
// third paragraph and keeps her own words in the first, which her page sends
// to the room as a step of its own and saves at once. Then Nell opens the
// page: it shows what Ada's shows, word for word, nothing in it twice, and the
// daemon keeps that, however long the two pages stay open. A summary an
// agent gave it, removed on Ada's page, goes from both pages and from what the
// daemon keeps, and the article stays as it was. A page that joins
// goes from the room's text at the version a save named; a save made while its
// own steps were still on their way once named that version with a text that
// already held them, and the page that joined did them again. The environment
// variables are those of walkthrough.mjs, and `SAVES_SAID`: print each save and
// each lot of steps Ada's page sends.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `chosentogether-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const pause = (ms) => new Promise((then) => setTimeout(then, ms));

const BODY = ['The first paragraph, which Ada adds to.', '', 'The second paragraph, which nobody changes.', '', 'The third paragraph, which both change.', ''].join('\n');
const FIRST = ' Ada keeps these words.';
const THIRD = ' Ada typed this.';
const AGENTS = 'The third paragraph, which both change, and which an agent made longer as a whole text.';

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await run(binary, ['register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code, '--url', url], { cwd: repo, env: as(hers) });
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Chosen', '--body', BODY, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.body ?? '';

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const writerOf = (page) => page.locator(`.topic-page[data-topic="${topic}"] .topic-post .ProseMirror`);
  /** Signed in, on the article, the room joined. */
  const opened = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(`${url}/topic/Chosen`);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await writerOf(page).locator('p', { hasText: 'The second paragraph' }).waitFor({ timeout: 15000 });
    await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });
    return page;
  };
  // What the article says: each paragraph's words, without the flags of others' carets drawn among them.
  const textOf = (page) =>
    writerOf(page).evaluate((one) =>
      [...one.querySelectorAll('p')]
        .map((line) => {
          const copy = line.cloneNode(true);
          for (const flag of copy.querySelectorAll('.live-caret')) flag.remove();
          return copy.textContent;
        })
        .join('\n'),
    );
  /** The cursor at the end of the paragraph saying `words`. */
  const atEnd = (page, words) =>
    page.evaluate((words) => {
      const root = document.querySelector('.topic-post .ProseMirror');
      root.focus();
      const line = [...root.querySelectorAll('p')].find((one) => one.textContent.includes(words));
      const range = document.createRange();
      range.selectNodeContents(line);
      range.collapse(false);
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
    }, words);
  const until = async (holds, what, read) => {
    let said;
    for (let asked = 0; asked < 75; asked += 1) {
      said = await read();
      if (holds(said)) return said;
      await pause(200);
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(said)}`);
  };

  // ── Ada types while her saves are held; an agent changes the same line ──
  const ada = await opened('ada@example.com');
  let open = () => {};
  const gate = new Promise((then) => (open = then));
  let held = 0;
  await ada.route(/\/api\/pages\/[^/]+$/, async (route) => {
    if (route.request().method() !== 'PATCH') return route.continue();
    held += 1;
    await gate;
    if (process.env.SAVES_SAID) console.log(`save ${route.request().postData()}`);
    await route.continue();
  });
  if (process.env.SAVES_SAID) {
    await ada.route(/\/live(\/steps)?$/, async (route) => {
      console.log(`live ${route.request().url().split('/').slice(-2).join('/')} ${route.request().postData()}`);
      const answer = await route.fetch();
      console.log(`  answered ${await answer.text()}`);
      await route.fulfill({ response: answer });
    });
  }
  await atEnd(ada, 'which Ada adds to.');
  await ada.keyboard.type(FIRST, { delay: 15 });
  await atEnd(ada, 'which both change.');
  await ada.keyboard.type(THIRD, { delay: 15 });
  await until((count) => count > 0, 'a save of what Ada typed on its way', async () => held);
  await cli('record', 'set', topic, `body=${BODY.replace('The third paragraph, which both change.', AGENTS)}`);
  open();

  // ── She takes the agent's third paragraph and keeps her first ───────────
  const chooser = ada.locator('.topic-choose');
  await chooser.waitFor({ timeout: 15000 });
  await chooser.getByRole('radio').filter({ hasText: 'Theirs' }).first().click();
  await chooser.getByRole('button', { name: 'Save what you chose' }).click();
  const wanted = ['The first paragraph, which Ada adds to.' + FIRST, 'The second paragraph, which nobody changes.', AGENTS].join('\n');
  await until((text) => text === wanted, "Ada's page to show what she chose", () => textOf(ada));
  await until((body) => body.includes(FIRST) && body.includes(AGENTS) && !body.includes(THIRD), 'the daemon to keep what she chose', bodyNow);
  await ada.screenshot({ path: `${out}/chosentogether-1-chosen-${scheme}.png` });

  // ── Nell opens it: the same words, nothing twice ────────────────────────
  const nell = await opened('nell@example.com');
  const theirs = await until((text) => text === wanted, `Nell's page to show what Ada's does, ${JSON.stringify(wanted)}`, () => textOf(nell)).catch(async (err) => {
    await nell.screenshot({ path: `${out}/chosentogether-2-nell-${scheme}.png` });
    throw err;
  });
  expect(`Ada's page unchanged by Nell's coming, got ${JSON.stringify(await textOf(ada))}`, (await textOf(ada)) === theirs);
  await nell.screenshot({ path: `${out}/chosentogether-2-nell-${scheme}.png` });
  // Past a save delay or two, whichever page saves for both: the daemon keeps what both show, and nothing in it twice.
  await pause(2500);
  const kept = await bodyNow();
  const lines = kept.split('\n').filter(Boolean);
  expect(`the daemon to keep what both show, got ${JSON.stringify(kept)}`, lines.join('\n') === wanted);
  expect(`both pages still the same, got ${JSON.stringify([await textOf(ada), await textOf(nell)])}`, (await textOf(ada)) === wanted && (await textOf(nell)) === wanted);

  // ── A summary removed on one page goes from both, and the article stays ─
  await cli('record', 'set', topic, 'summary=What is known now.');
  const summaryOf = (page) => page.locator(`.topic-page[data-topic="${topic}"] .topic-summary`);
  for (const page of [ada, nell]) await summaryOf(page).locator('.ProseMirror p', { hasText: 'What is known now.' }).waitFor({ timeout: 15000 });
  await summaryOf(ada).getByRole('button', { name: 'Remove summary' }).click();
  const summaryNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.summary ?? '';
  await until((summary) => summary === '', 'the daemon to keep no summary', summaryNow);
  for (const page of [ada, nell]) await summaryOf(page).waitFor({ state: 'detached', timeout: 15000 });
  expect(`the article as it was on both pages, got ${JSON.stringify([await textOf(ada), await textOf(nell)])}`, (await textOf(ada)) === wanted && (await textOf(nell)) === wanted);
  expect(`the daemon's article as it was, got ${JSON.stringify(await bodyNow())}`, (await bodyNow()).split('\n').filter(Boolean).join('\n') === wanted);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/chosentogether-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
