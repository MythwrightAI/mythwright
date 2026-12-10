// A change of a long text asked for, drawn on its line's page as a code
// review draws a change (`views/askedpart.tsx`, `views/linediff.tsx`), in
// a part as wide as its page (card 1281).
//
//   DAEMON=../target/debug/factory node scripts/askeddiff.mjs [out-dir]
//
// Ada owns the factory. A project's table of settings has a `note` that
// takes `admin`, holding thirty lines; an agent of the project asks, with
// its own credential, for one line of the note to be changed, one taken
// out and two put in, and the record's title from one word to another.
// On the page of the line that tells her, at 1280 wide and on a phone at
// 390: the title is a value beside a value; the note a difference, the
// lines taken out drawn on red with − and those put in on green with +,
// the word that changed marked inside its line, the kept lines folded
// round the changes behind a press that says how many and opens them;
// the difference as wide as the part, which is as wide as its page; no
// line of it outside its box, and nothing of the page to scroll sideways.
// Side by side shows the two texts whole, and Changes the difference
// again. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'askeddiff-data');
const home = join(out, 'askeddiff-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const SETTINGS = blueprint({
  name: 'settings',
  steps: [
    {
      key: 'table',
      do: 'collection.ensure',
      with: { project: 'shop', name: 'settings', fields: { title: { type: 'text' }, note: { type: 'text', takes: 'admin' } } },
    },
  ],
});

// Thirty lines; asked: the tenth's one word changed, the twentieth taken out and two put in after the twenty-fifth.
const before = Array.from({ length: 30 }, (_, at) => (at === 9 ? 'Line 10: the door is quiet at night.' : `Line ${at + 1}: kept as it was.`));
const after = before.map((line) => line.replace('quiet', 'loud')).filter((_, at) => at !== 19);
after.splice(24, 0, 'A new line put in, long enough to wrap on a phone and never push the page sideways at all.', 'And another.');
const BEFORE = `${before.join('\n')}\n`;
const AFTER = `${after.join('\n')}\n`;

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, SETTINGS);
  await cli('apply', 'settings', '--project', 'shop');
  await cli('record', 'add', 'shop', 'settings', 'title=Front', `note=${BEFORE}`);
  await cli('channel', 'create', 'talk', '--project', 'shop');
  await cli('agent', 'add', 'helper', '--project', 'shop', '--channel', 'talk', '--template', 'helper', '--yes');
  const token = (await readFile(join(data, 'slots', 'helper', 'token'), 'utf8')).trim();
  const said = await cli('ask', 'shop-settings-1', `note=${AFTER}`, 'title=Back', '--why', 'the door is loud now', '--channel', 'talk', '--token', token, '--json');
  const asked = JSON.parse(said.stdout).ask.ask;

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  // The page of the line that tells of the ask, opened from the box.
  const opened = async (page, how) => {
    if (how === 'tap') {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
      await page.locator('.rail .rail-inbox').first().tap();
    } else {
      await page.locator('.rail .rail-inbox').first().click();
      await page.mouse.move(900, 700);
    }
    const line = page.getByRole('navigation', { name: 'Inbox' }).locator('.inbox-line', { hasText: 'helper asks to change shop-settings-1' }).first();
    await line.locator('.inbox-press')[how]({ position: { x: 24, y: 10 } });
    const part = page.locator(`.inbox-page .told-change[data-ask="${asked}"]`);
    await part.waitFor();
    // On a phone the side panel goes from over the page as the page opens: gone before anything is looked at.
    if (how === 'tap') await sideSettled(page);
    return part;
  };

  // What is drawn, by its boxes and colours: the part, the difference and its lines, against the page and the window.
  const drawn = (page) =>
    page.evaluate(() => {
      const box = (one) => one?.getBoundingClientRect() ?? null;
      const shown = document.querySelector('.inbox-page');
      const message = document.querySelector('.inbox-page-message');
      const diff = document.querySelector('.told-change .line-diff');
      const lines = [...document.querySelectorAll('.told-change .line-diff-line')].map((one) => ({
        kind: one.dataset.kind,
        mark: one.querySelector('.line-diff-mark')?.textContent ?? '',
        text: one.querySelector('.line-diff-text')?.textContent ?? '',
        ground: getComputedStyle(one).backgroundColor,
        box: box(one),
      }));
      const page = box(shown);
      const inner = shown ? page.width - (shown.offsetWidth - shown.clientWidth) : 0;
      return {
        page: page && { left: page.left, right: page.left + inner, width: inner },
        message: box(message),
        diff: box(diff),
        lines,
        folds: [...document.querySelectorAll('.told-change .line-diff-fold')].map((one) => one.textContent.trim()),
        words: {
          removed: [...document.querySelectorAll('.told-change del.line-diff-word')].map((one) => one.textContent),
          added: [...document.querySelectorAll('.told-change ins.line-diff-word')].map((one) => one.textContent),
        },
        sideways: document.documentElement.scrollWidth - window.innerWidth,
        within: shown ? shown.scrollWidth - shown.clientWidth : 0,
        boxSideways: diff ? diff.scrollWidth - diff.clientWidth : 0,
        windowWidth: window.innerWidth,
      };
    });
  /** The red, green and blue of a colour as the browser says it. */
  const rgb = (colour) => (colour.match(/[\d.]+/g) ?? []).map(Number);

  const held = async (page, part, at) => {
    const title = part.locator('.told-change-cell[data-cell="title"]');
    expect(`at ${at}, the title a value beside a value`, (await title.locator('.told-change-was').textContent()).trim() === 'Front' && (await title.locator('.told-change-to').textContent()).trim() === 'Back');
    expect(`at ${at}, no difference drawn for a word`, (await title.locator('.line-diff').count()) === 0);
    const one = await drawn(page);
    expect(`at ${at}, the note drawn as a difference`, one.diff !== null);
    const removed = one.lines.filter((line) => line.kind === 'removed');
    const added = one.lines.filter((line) => line.kind === 'added');
    expect(
      `at ${at}, two lines taken out and three put in, got ${JSON.stringify(removed.map((l) => l.text))} and ${JSON.stringify(added.map((l) => l.text))}`,
      removed.length === 2 && added.length === 3 && removed.some((l) => l.text.includes('Line 20: kept')) && added.some((l) => l.text.includes('And another.')),
    );
    expect(`at ${at}, − beside each line taken out and + beside each put in`, removed.every((l) => l.mark === '−') && added.every((l) => l.mark === '+'));
    expect(
      `at ${at}, lines taken out on red and put in on green, got ${removed[0].ground} and ${added[0].ground}`,
      rgb(removed[0].ground)[0] > rgb(removed[0].ground)[1] && rgb(added[0].ground)[1] > rgb(added[0].ground)[0] && rgb(removed[0].ground)[3] > 0 && rgb(added[0].ground)[3] > 0,
    );
    expect(`at ${at}, the word that changed marked inside its line, got ${JSON.stringify(one.words)}`, one.words.removed.includes('quiet') && one.words.added.includes('loud'));
    expect(`at ${at}, kept lines folded round the changes, got ${JSON.stringify(one.folds)}`, one.folds.length >= 2 && one.folds.every((fold) => /^\d+ unchanged lines?$/.test(fold)));
    // The part as wide as its page (but its margins), and the difference as wide as the part (but its padding).
    expect(`at ${at}, the part as wide as its page, got ${one.message.width} of ${one.page.width}`, one.message.width >= one.page.width - 48);
    expect(`at ${at}, the difference as wide as the part, got ${one.diff.width} of ${one.message.width}`, one.diff.width >= one.message.width - 40);
    const outside = one.lines.filter((line) => line.box.left < one.diff.left - 0.5 || line.box.right > one.diff.right + 0.5);
    expect(`at ${at}, every line inside the difference's box, got ${outside.map((l) => l.text.slice(0, 20))}`, outside.length === 0);
    expect(`at ${at}, the difference inside the window, got ${one.diff.right} of ${one.windowWidth}`, one.diff.right <= one.windowWidth + 0.5);
    expect(`at ${at}, nothing to scroll sideways, got ${one.sideways}px, ${one.within}px and ${one.boxSideways}px`, one.sideways <= 0 && one.within <= 0 && one.boxSideways <= 0);
    return one;
  };

  const look = async (page, part, at, opens) => {
    await page.screenshot({ path: `${out}/askeddiff-${at}.png`, fullPage: false });
    const one = await held(page, part, at);
    // The word beside the difference, and what may be done under them.
    await part.locator('.told-change-acts').scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/askeddiff-${at}-title.png` });
    // The first fold opened: its lines drawn, kept and dimmed, and one fold fewer.
    const sames = one.lines.filter((line) => line.kind === 'same').length;
    await part.locator('.line-diff-fold').first()[opens]();
    const opened = await drawn(page);
    expect(`at ${at}, a fold opened to its lines, got ${opened.folds.length} folds`, opened.folds.length === one.folds.length - 1 && opened.lines.filter((line) => line.kind === 'same').length > sames);
    await part.locator('.line-diff-removed').first().scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/askeddiff-${at}-changes.png` });
    // Side by side: the two texts whole, and Changes the difference again.
    await part.getByRole('tab', { name: 'Side by side', exact: true })[opens]();
    const sides = await part.locator('.told-change-raw').allTextContents();
    expect(`at ${at}, the two texts side by side, whole`, sides.length === 2 && sides[0] === BEFORE && sides[1] === AFTER);
    const wide = await drawn(page);
    expect(`at ${at}, side by side nothing to scroll sideways, got ${wide.sideways}px and ${wide.within}px`, wide.sideways <= 0 && wide.within <= 0);
    await page.screenshot({ path: `${out}/askeddiff-${at}-sides.png` });
    await part.getByRole('tab', { name: 'Changes', exact: true })[opens]();
    await part.locator('.line-diff').waitFor();
  };

  const desk = await signedIn({ viewport: { width: 1280, height: 860 } });
  await look(desk, await opened(desk, 'click'), 1280, 'click');
  await desk.close();
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await look(phone, await opened(phone, 'tap'), 390, 'tap');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
