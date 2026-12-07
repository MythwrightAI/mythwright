// A library's document written by one person without pause on a slow
// daemon, and the same line by two at once (card 847): nobody is ever asked
// to choose between what they wrote and what they wrote a moment before.
//
//   DAEMON=../target/debug/factory node scripts/typedalone.mjs [out-dir]
//
// Shop's library has a document, Opening hours. Ada opens it in the page's
// editor and types at the end of its last line for several of the page's
// save delays, pausing a little past each now and then and ending a pause on a
// space, while every save the page sends is held a while before the daemon
// has it and its answer a while after: several saves are on their way while
// more is typed. The chooser (Yours or Theirs) never shows, and the daemon
// keeps everything she typed. Then Nell opens it too, and both type at once
// at the end of the same line: both pages come to the same text with the
// words of both, the daemon keeps it, and neither is asked to choose. The
// environment variables are those of walkthrough.mjs, and `CPU_SLOW`: how many
// times slower each browser's page is run (Chromium's own throttling). At 4,
// eight at once on two processors, as a loaded gate ran it, the page behind a
// save lost its words (card 1005), which it never does now.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `typedalone-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const hers = join(out, `${own}-home-nell`);
const HOURS = '# Opening hours\n\nNine to five, most days.\n\nClosed on the first of the month.\n';
// How long each save is held on its way to the daemon, and its answer on its way back: past the page's save delay.
const HELD_MS = Number(process.env.HELD_MS ?? 900);

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const pause = (ms) => new Promise((then) => setTimeout(then, ms));

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await run(binary, ['register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code, '--url', url], { cwd: repo, env: as(hers) });
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'hours.md'), HOURS);
  await cli('apply', 'std/docs', '--project', 'shop');
  const onDisk = () => readFile(join(docs, 'hours.md'), 'utf8');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Signed in with the document open in the page's editor, the room joined; every save slowed both ways. */
  const opened = async (email, password = 'correct horse') => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    if (process.env.CPU_SLOW) {
      const cdp = await context.newCDPSession(page);
      await cdp.send('Emulation.setCPUThrottlingRate', { rate: Number(process.env.CPU_SLOW) });
    }
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    page.saves = 0;
    page.flying = 0;
    page.mostFlying = 0;
    await page.route(/\/api\/pages\/[^/]+$/, async (route) => {
      if (route.request().method() !== 'PATCH') return route.continue();
      page.saves += 1;
      page.flying += 1;
      page.mostFlying = Math.max(page.mostFlying, page.flying);
      await pause(HELD_MS);
      const answer = await route.fetch();
      if (process.env.SAVES_SAID) console.log(`sent ${route.request().postData()}\nanswered ${await answer.text()}`);
      await pause(HELD_MS);
      page.flying -= 1;
      await route.fulfill({ response: answer });
    });
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill(password);
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    const resources = page.getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    await page.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).first().click();
    // In a tab of its own, as Ctrl opens it: a press alone peeks at it in the drawer (card 872, docpeek.mjs).
    await page.locator('.library-line', { hasText: 'Opening hours' }).locator('.rows-line').click({ modifiers: ['Control'] });
    await page.locator('.topic-post .ProseMirror p', { hasText: 'Closed on the first' }).waitFor();
    await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });
    return page;
  };
  /** The cursor at the end of the line saying `words`. */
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
  const chooser = (page) => page.locator('.topic-choose');
  const lineOf = (page, words) =>
    page.locator('.topic-post .ProseMirror p', { hasText: words }).evaluate((one) => {
      const copy = one.cloneNode(true);
      for (const flag of copy.querySelectorAll('.live-caret')) flag.remove();
      return copy.textContent;
    });
  const savedSays = (page, word, what) =>
    page.waitForFunction((word) => document.querySelector('.topic-top .topic-saved')?.dataset.said === word, word, { timeout: 30000 }).catch(async () => {
      throw new Error(`expected the mark to stand for ${word} ${what}, got ${JSON.stringify(await page.locator('.topic-top .topic-saved').getAttribute('data-said').catch(() => null))}`);
    });
  /** Waits until the file says `holds`, as the daemon keeps it: asked a fifth of a second apart, for twenty seconds at most. */
  const onDiskHolds = async (holds, what) => {
    let said = '';
    for (let asked = 0; asked < 100; asked += 1) {
      said = await onDisk();
      if (holds(said)) return said;
      await pause(200);
    }
    throw new Error(`expected the file to say ${what}, got ${JSON.stringify(said)}`);
  };

  // ── One writer, without pause, over several saves on their way ──────────
  const ada = await opened('ada@example.com');
  await atEnd(ada, 'Closed on the first');
  // Words typed a letter at a time, with a pause past the page's save delay after some, one ending on a space.
  const said = [' Open late', ' on Fridays ', 'and', ' Saturdays', ' in summer', ', and', ' till nine', ' at the', ' sale.'];
  let typed = '';
  for (const [nth, words] of said.entries()) {
    await ada.keyboard.type(words, { delay: 25 });
    typed += words;
    if (nth % 2 === 1) await pause(1100);
    expect(`no chooser while she types alone, after ${JSON.stringify(typed)} (${ada.saves} saves sent)`, (await chooser(ada).count()) === 0);
  }
  const whole = `Closed on the first of the month.${typed}`;
  expect(`what she typed in the editor, got ${JSON.stringify(await lineOf(ada, 'Closed on the first'))}`, (await lineOf(ada, 'Closed on the first')) === whole);
  await savedSays(ada, 'Saved', 'once she stopped');
  expect(`no chooser once it is saved (${ada.saves} saves sent)`, (await chooser(ada).count()) === 0);
  expect(`several saves sent while she typed, got ${ada.saves}`, ada.saves >= 3);
  expect(`one save of the document on its way at a time, got ${ada.mostFlying} at once`, ada.mostFlying === 1);
  await onDiskHolds((text) => text.includes(whole), 'everything she typed');
  await ada.screenshot({ path: `${out}/typedalone-1-alone-${scheme}.png` });

  // ── Two writers at once, at the end of the same line ────────────────────
  const nell = await opened('nell@example.com');
  await atEnd(ada, 'Nine to five');
  await atEnd(nell, 'Nine to five');
  await Promise.all([ada.keyboard.type(' Ada was here.', { delay: 30 }), nell.keyboard.type(' Nell was here.', { delay: 30 })]);
  let both = ['', ''];
  for (let asked = 0; asked < 100; asked += 1) {
    both = [await lineOf(ada, 'Nine to five'), await lineOf(nell, 'Nine to five')];
    if (both[0] === both[1] && both[0].includes('Ada was here.') && both[0].includes('Nell was here.')) break;
    await pause(200);
  }
  expect(`both pages with the words of both, got ${JSON.stringify(both)}`, both[0] === both[1] && both[0].includes('Ada was here.') && both[0].includes('Nell was here.'));
  // The page that saves for both is the first here, Ada's.
  await savedSays(ada, 'Saved', 'once both stopped');
  expect('no chooser on either page', (await chooser(ada).count()) === 0 && (await chooser(nell).count()) === 0);
  await onDiskHolds((text) => text.includes(both[0]) && text.includes(whole), 'what both typed');
  await nell.screenshot({ path: `${out}/typedalone-2-both-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/typedalone-failed-${nth}.png` }).catch(() => undefined);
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
