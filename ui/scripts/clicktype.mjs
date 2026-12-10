// Where a press puts the cursor, what is typed at once lands, however busy
// the page (`write/pressed.ts`). Run it crowded: the fault it holds to came
// only when the page heard late.
//
//   DAEMON=../target/debug/factory node scripts/clicktype.mjs [out-dir]
//
// Ada's long article is written in place. As it is opened, she presses at
// the end of its last paragraph and types at once: the words land there,
// not at the top. Shown again after another tab, the same. She chooses
// words, comments on them in their card and puts the card away with Escape,
// then presses at the end of another paragraph and types at once: the
// words land where she pressed, and the words chosen before are still
// there, not typed over. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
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
const data = join(out, 'clicktype-data');
const home = join(out, 'clicktype-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const PARAGRAPHS = Array.from({ length: 24 }, (_, at) => `Paragraph ${at + 1} of the ledger, which is long enough to scroll.`);
const ARTICLE = [...PARAGRAPHS, 'The last words of it.'].join('\n\n') + '\n';

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const ledger = JSON.parse((await cli('page', 'make', '--discussion', 'Ledger', '--body', ARTICLE, '--json')).stdout).id;
  await cli('page', 'make', '--discussion', 'Other', '--body', 'Another page.\n');
  const bodyNow = async () => JSON.parse((await cli('page', 'show', ledger, '--json')).stdout).page?.data?.body ?? '';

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
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/topic/Other`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'Another page.' }), 'the other page');
  await page.evaluate((to) => (location.hash = to), `#/topic/${encodeURIComponent(ledger)}`);
  const writer = page.locator(`.topic-page[data-topic="${ledger}"] .topic-post .ProseMirror`);
  const kept = async (holds, what) => {
    let body = '';
    for (let asked = 0; asked < 75; asked += 1) {
      body = await bodyNow();
      if (holds(body)) return body;
      await page.evaluate(() => new Promise((then) => setTimeout(then, 200)));
    }
    throw new Error(`expected the daemon to keep ${what}, got ${JSON.stringify(body.slice(0, 400))}`);
  };
  /** Presses at the very end of the paragraph saying `words`, as a person does, and types at once. */
  const pressAndType = async (words, typed) => {
    // In the room's editor: the one drawn while it is joined is put away for it, and takes no keyboard.
    // Every document of the page (its summary and its article) has joined its room: none still drawn while it joins.
    await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
    const paragraph = writer.locator('p', { hasText: words });
    await paragraph.scrollIntoViewIfNeeded();
    const box = await paragraph.boundingBox();
    // Just inside the end of its last line.
    const end = await paragraph.evaluate((one) => {
      const range = document.createRange();
      range.selectNodeContents(one);
      const lines = [...range.getClientRects()];
      const last = lines.at(-1);
      return { x: last.right - 2, y: last.top + last.height / 2 };
    });
    expect(`the paragraph "${words}" drawn`, box !== null);
    // At once: a key the editor answers itself (Enter makes a line of its own) and the words, as fast as the keys go.
    await page.mouse.click(end.x, end.y);
    await page.keyboard.press('End');
    await page.keyboard.press('Enter');
    await page.keyboard.type(typed);
  };

  // ── As it is opened: pressed at its end, typed at once ──────────────────
  await shown(writer.locator('p', { hasText: 'The last words of it.' }), 'the ledger written in place');
  await pressAndType('The last words of it.', 'One.');
  let body = await kept((now) => now.includes('The last words of it.\n\nOne.'), 'the words typed where she pressed, at the end');
  expect(`nothing typed at the top, got ${JSON.stringify(body.slice(0, 80))}`, body.startsWith('Paragraph 1 of the ledger'));

  // ── Shown again after another tab: the same ─────────────────────────────
  await page.locator('.tab', { hasText: 'Other' }).first().click();
  await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'Another page.' }), 'the other tab');
  await page.locator('.tab', { hasText: 'Ledger' }).first().click();
  await shown(writer.locator('p', { hasText: 'One.' }), 'the ledger again');
  await pressAndType('Paragraph 20 of', 'Two.');
  body = await kept((now) => now.includes('Paragraph 20 of the ledger, which is long enough to scroll.\n\nTwo.'), 'the words typed where she pressed, once the tab is shown again');
  expect('nothing typed at the top once the tab is shown again', body.startsWith('Paragraph 1 of the ledger'));

  // ── Words chosen and commented on, the card put away, pressed elsewhere ──
  await page.evaluate((id) => {
    const root = document.querySelector(`.topic-page[data-topic="${id}"] .topic-post .ProseMirror`);
    const paragraph = [...root.querySelectorAll('p')].find((one) => one.textContent.includes('Paragraph 3 of'));
    paragraph.scrollIntoView({ block: 'center' });
    const text = paragraph.firstChild;
    root.focus();
    const range = document.createRange();
    range.setStart(text, 0);
    range.setEnd(text, text.textContent.length);
    document.getSelection().removeAllRanges();
    document.getSelection().addRange(range);
  }, ledger);
  const bar = page.locator('.select-bar:not([hidden])');
  await shown(bar, 'the bar over the words chosen');
  await bar.getByRole('button', { name: 'Comment', exact: true }).click();
  const box = page.locator('.topic-margin-card.active').getByRole('textbox', { name: 'Add a comment' });
  await shown(box, "the card's box");
  await box.fill('A comment on it.');
  await page.keyboard.press('Enter');
  await shown(page.locator('.topic-margin-card .comment', { hasText: 'A comment on it.' }), 'the comment said');
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
  await page.keyboard.press('Escape');
  await pressAndType('Paragraph 5 of', 'Three.');
  body = await kept((now) => now.includes('Paragraph 5 of the ledger, which is long enough to scroll.\n\nThree.'), 'the words typed where she pressed after the card was put away');
  expect(`the words chosen before still there, not typed over: ${JSON.stringify(body.slice(0, 400))}`, body.includes('Paragraph 3 of the ledger, which is long enough to scroll.') && body.split('Three.').length === 2);
  await page.screenshot({ path: `${out}/clicktype-01${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/clicktype-failed${looked}.png` }).catch(() => undefined);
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
