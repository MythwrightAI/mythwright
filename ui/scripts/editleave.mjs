// Leaving a topic's article being written is plain: its head says Editing
// and offers Done and Cancel, in sight wherever the page is scrolled.
//
//   DAEMON=../target/debug/factory node scripts/editleave.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal a long article with a
// summary and five headings (Handbook). Edit at its head puts Editing, Cancel
// and Done there, with the tools under them, and the article being written
// stands apart from what is read. Scrolled to its foot, Done is still in
// view, over nothing and under nothing, the Contents column below the head;
// Done saves, and the page then reads what was saved, read again too. Escape
// with nothing changed leaves at once; with a change it asks, and Keep editing
// keeps the change; Escape that puts away the slash picker, or the drawer,
// leaves nothing. Ctrl and S saves and stays, in the article and from
// elsewhere on the page, and the browser's own save is kept from happening.
// The summary's small Edit says Editing at the head too. At a phone's width
// nothing lies over anything else, at the top and at the foot. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK` among
// them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { closePane, openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'editleave-data');
const home = join(out, 'editleave-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// Paragraphs long enough that the article is several windows long.
const words = (what, lines = 9) => Array.from({ length: lines }, (_, nth) => `${what} line ${nth + 1}: what is known of it is written here at some length, so that the page scrolls.`).join(' ');
const HANDBOOK = [
  'The handbook of the shop, read from the top.',
  '',
  '# Getting started',
  words('Getting started'),
  '',
  '## Installing',
  words('Installing'),
  '',
  '## First run',
  words('First run'),
  '',
  '# Rolling back',
  words('Rolling back'),
  '',
  '## Rollback steps',
  words('Rollback steps', 40),
  '',
  'The last paragraph of the handbook.',
  '',
].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const handbook = JSON.parse((await cli('topic', 'make', 'Handbook', '--body', HANDBOOK, '--json')).stdout).id;
  await cli('record', 'set', handbook, 'summary=The shop is run from this handbook.');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const DESK = { viewport: { width: 1280, height: 860 } };
  const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 };
  const signedIn = async (to, how = DESK) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const gone = async (locator, what) => {
    await locator.waitFor({ state: 'detached', timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.topic-page');
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.topic-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };
  /** Scrolls what scrolls the page to its foot, and waits until the article's last paragraph is in the window. */
  const toFoot = async (on) => {
    await on.evaluate(() => {
      for (let up = document.querySelector('.topic-post'); up; up = up.parentElement) if (up.scrollHeight > up.clientHeight + 1 && getComputedStyle(up).overflowY !== 'visible') up.scrollTop = up.scrollHeight;
    });
    await on
      .waitForFunction(
        () => {
          const last = [...document.querySelectorAll('.topic-post p')].find((one) => one.textContent.includes('The last paragraph'));
          const box = last?.getBoundingClientRect();
          return box && box.bottom > 0 && box.top < window.innerHeight;
        },
        null,
        { timeout: 10000 },
      )
      .catch(() => {
        throw new Error('expected the foot of the article in the window once scrolled there');
      });
  };
  /** Whether the head's Done is wholly in the window and is what a press at its middle meets: nothing lies over it. */
  const doneInSight = (on) =>
    on.evaluate(() => {
      const done = document.querySelector('.topic-page-head .topic-editing-done');
      if (!done) return 'there is no Done';
      const box = done.getBoundingClientRect();
      if (box.top < 0 || box.bottom > window.innerHeight || box.left < 0 || box.right > window.innerWidth) return `Done is out of the window at ${JSON.stringify(box)}`;
      const met = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      return met && done.contains(met) ? null : `Done is under ${met?.className || met?.tagName}`;
    });
  const at = (title) => `${url}/topic/${encodeURIComponent(title)}`;

  const page = await signedIn(at('Handbook'));
  const article = page.locator(`.topic-page[data-topic="${handbook}"]`);
  const head = article.locator('.topic-page-head');
  const mark = head.locator('.topic-editing-mark');
  const done = head.getByRole('button', { name: 'Done', exact: true });
  const cancel = head.getByRole('button', { name: 'Cancel', exact: true });
  const writer = article.locator('.topic-post .ProseMirror');
  const read = article.locator('.topic-post .topic-doc-read');
  const edit = head.locator('button.topic-edit');
  /** Edit at the head, and the cursor in the article. */
  const editing = async (what) => {
    await edit.click();
    await shown(writer, `the editor once Edit is pressed ${what}`);
    await page.waitForFunction(() => Boolean(document.activeElement?.closest('.topic-post .ProseMirror')), null, { timeout: 10000 }).catch(() => {
      throw new Error(`expected the cursor in the article ${what}`);
    });
  };
  /** Left, with the article read again and nothing said at the head of writing it. */
  const left = async (what) => {
    await gone(writer, `the editor closed ${what}`);
    await shown(read.first(), `the article read ${what}`);
    await gone(mark, `no Editing at the head ${what}`);
    expect(`no Done or Cancel at the head ${what}`, (await done.count()) === 0 && (await cancel.count()) === 0);
    await shown(edit, `Edit at the head again ${what}`);
  };

  // ── Edit puts Done and Cancel in the head ───────────────────────────────
  await shown(read.filter({ hasText: 'The handbook of the shop' }), 'the article read');
  expect('nothing said of writing while it is read', (await mark.count()) === 0 && (await done.count()) === 0);
  await editing('at the head');
  await shown(mark.filter({ hasText: 'Editing' }), 'Editing at the head');
  expect('Done and Cancel at the head', (await done.isVisible()) && (await cancel.isVisible()));
  expect('Done the primary button', await done.evaluate((one) => one.classList.contains('primary')));
  await shown(head.getByRole('toolbar', { name: 'Formatting' }), 'the tools under them at the head');
  expect('the head kept in sight as the page scrolls', (await head.evaluate((one) => getComputedStyle(one).position)) === 'sticky');
  const apart = await article.locator('.topic-post .topic-doc').evaluate((one) => {
    const style = getComputedStyle(one);
    return style.boxShadow !== 'none' && style.backgroundColor !== getComputedStyle(one.closest('.view') ?? document.body).backgroundColor;
  });
  expect('the article being written standing apart from what is read', apart);
  expect('the summary open with it', (await article.locator('.topic-summary .ProseMirror').count()) === 1);
  await laid(page, 'as the article is written');
  await page.screenshot({ path: `${out}/editleave-01-editing${looked}.png` });

  // ── Done in view at the foot ────────────────────────────────────────────
  await toFoot(page);
  const sight = await doneInSight(page);
  expect(`Done in view at the foot of the article: ${sight}`, sight === null);
  const under = await page.evaluate(() => {
    const head = document.querySelector('.topic-page-head').getBoundingClientRect();
    const contents = document.querySelector('nav.contents')?.getBoundingClientRect();
    return contents ? contents.top - head.bottom : null;
  });
  expect(`the Contents column below the head, not under it, got ${under}px`, under !== null && under >= -1);
  await laid(page, 'scrolled to the foot as the article is written');
  await page.screenshot({ path: `${out}/editleave-02-foot${looked}.png` });

  // ── Done saves, and the page reads what was saved ───────────────────────
  await writer.locator('p', { hasText: 'The last paragraph' }).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' Saved by Done.');
  await shown(article.locator('.topic-doc.unsaved'), 'what was typed said to be not saved');
  await done.click();
  await left('once Done is pressed');
  await shown(read.filter({ hasText: 'The last paragraph of the handbook. Saved by Done.' }), 'the article read with what Done saved');
  await page.reload();
  await shown(read.filter({ hasText: 'The last paragraph of the handbook. Saved by Done.' }), 'what Done saved read again after a reload');

  // ── Escape with nothing changed leaves at once ──────────────────────────
  await editing('to leave by Escape');
  await page.keyboard.press('Escape');
  await left('by Escape with nothing changed');
  expect('nothing asked', (await page.locator('.modal').count()) === 0);

  // ── Escape with a change asks; Keep editing keeps it ────────────────────
  await editing('to type in and press Escape');
  await page.keyboard.type('Kept while asked. ');
  await shown(article.locator('.topic-doc.unsaved'), 'the change said to be not saved');
  await page.keyboard.press('Escape');
  const dialog = page.getByRole('dialog');
  await shown(dialog.getByText('Discard your changes?'), 'Escape asking before the change goes');
  await page.screenshot({ path: `${out}/editleave-03-asks${looked}.png` });
  await dialog.getByRole('button', { name: 'Keep editing' }).click();
  await gone(page.locator('.modal'), 'the question put away');
  await shown(writer.filter({ hasText: 'Kept while asked.' }), 'the change kept by Keep editing');
  expect('still Editing', await mark.isVisible());

  // Escape that puts away the slash picker, or the drawer, leaves nothing.
  await writer.locator('p').first().click();
  await page.keyboard.press('End');
  await page.keyboard.press('Enter');
  await page.keyboard.type('/');
  const picker = article.locator('.block-menu:not([hidden])');
  await shown(picker, 'the slash picker');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('.topic-post .block-menu:not([hidden])'), null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the slash picker put away by Escape');
  });
  expect('still Editing once the picker is put away, with nothing asked', (await mark.isVisible()) && (await page.locator('.modal').count()) === 0);
  await page.keyboard.press('Backspace');
  await openPane(page, 'details');
  await page.screenshot({ path: `${out}/editleave-06-drawer${looked}.png` });
  const beside = await doneInSight(page);
  expect(`Done in view beside the drawer, under nothing of it: ${beside}`, beside === null);
  await page.screenshot({ path: `${out}/editleave-06-drawer${looked}.png` });
  await page.keyboard.press('Escape');
  await gone(page.locator('.drawer'), 'the drawer put away by Escape');
  expect('still Editing once the drawer is put away, with nothing asked', (await mark.isVisible()) && (await page.locator('.modal').count()) === 0);
  await closePane(page);

  // Cancel asks too, and Discard lets the change go.
  await cancel.click();
  await shown(dialog.getByText('Discard your changes?'), 'Cancel asking before the change goes');
  await dialog.getByRole('button', { name: 'Discard', exact: true }).click();
  await left('once the change is discarded');
  expect('the change gone', (await read.filter({ hasText: 'Kept while asked.' }).count()) === 0);

  // ── Ctrl and S saves and stays ──────────────────────────────────────────
  // Whether the browser was kept from saving the page: read once the key has gone everywhere it goes.
  await page.evaluate(() => {
    window.savedKeys = [];
    window.addEventListener('keydown', (event) => event.key === 's' && event.ctrlKey && setTimeout(() => window.savedKeys.push(event.defaultPrevented)));
  });
  await editing('to save by the keys');
  await page.keyboard.type('Saved by keys. ');
  await page.keyboard.press('Control+s');
  await gone(article.locator('.topic-doc.unsaved'), 'nothing unsaved once Ctrl and S is pressed in the article');
  expect('still Editing once saved by the keys', (await mark.isVisible()) && (await writer.count()) === 1);
  // And from elsewhere on the page, nothing having the keyboard.
  await page.keyboard.type('And from the page. ');
  await page.evaluate(() => document.activeElement?.blur());
  await page.keyboard.press('Control+s');
  await gone(article.locator('.topic-doc.unsaved'), 'nothing unsaved once Ctrl and S is pressed with nothing holding the keyboard');
  expect('still Editing once saved from the page', (await mark.isVisible()) && (await writer.count()) === 1);
  const kept = await page.evaluate(() => new Promise((then) => setTimeout(() => then(window.savedKeys))));
  expect(`the browser's own save kept from happening each time, got ${JSON.stringify(kept)}`, kept.length === 2 && kept.every(Boolean));
  await page.keyboard.press('Escape');
  await left('by Escape once all was saved');
  await shown(read.filter({ hasText: 'Saved by keys. And from the page. The handbook of the shop' }), 'what the keys saved, read');

  // ── The summary's own Edit ──────────────────────────────────────────────
  await article.locator('.topic-summary').hover();
  await article.getByRole('button', { name: 'Edit summary' }).click();
  await shown(article.locator('.topic-summary .ProseMirror'), 'the summary being written');
  await shown(mark, 'Editing at the head as the summary is written');
  await done.click();
  await gone(article.locator('.topic-summary .ProseMirror'), 'the summary read once Done is pressed');
  await gone(mark, 'no Editing once the summary is left');

  // ── A phone ─────────────────────────────────────────────────────────────
  const phone = await signedIn(at('Handbook'), PHONE);
  const small = phone.locator(`.topic-page[data-topic="${handbook}"]`);
  await shown(small.locator('.topic-post .topic-doc-read'), 'the article read on a phone');
  await small.locator('.topic-page-head button.topic-edit').tap();
  await shown(small.locator('.topic-post .ProseMirror'), 'the editor on a phone');
  await shown(small.locator('.topic-page-head .topic-editing-done'), 'Done at the head on a phone');
  await laid(phone, "as the article is written at a phone's width");
  await phone.screenshot({ path: `${out}/editleave-04-phone${looked}.png` });
  await toFoot(phone);
  const onPhone = await doneInSight(phone);
  expect(`Done in view at the foot on a phone: ${onPhone}`, onPhone === null);
  await laid(phone, "scrolled to the foot at a phone's width");
  await phone.screenshot({ path: `${out}/editleave-05-phone-foot${looked}.png` });
  await small.locator('.topic-page-head .topic-editing-done').tap();
  await gone(small.locator('.topic-post .ProseMirror'), 'the editor closed by Done on a phone');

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
