// The tools of what is written in a topic stand over its reading column
// (`EditingTools` in `views/topicheld.tsx`), not over its Contents.
//
//   DAEMON=../target/debug/factory node scripts/toolsline.mjs [out-dir]
//
// Ada writes in a long article, with its Contents beside it. The line of
// tools is a row of its own under the page's top row (card 848; on the title's
// line before), over the column alone and centred over its text where every tool fits (card 959; filling from where
// the text begins where some fold under "…", as at 780 px in the largest text), the line under it as wide as the tools,
// by their boxes, in every way a page may stand (nothing chosen,
// Left, Centred, Full width), with the Contents shown and hidden, with the
// drawer open, and held under the page's top row (which stays at the top of
// the page as it scrolls) while she writes. At a phone's width it stays at the head's left, as it always was.
// The environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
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
const data = join(out, 'toolsline-data');
const home = join(out, 'toolsline-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const PARAGRAPH = 'A ledger of quinces is kept by the season, each crate weighed as it comes in and again as it goes out, so that what was lost between the two is known by the week.';

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'The ledger', '--body', Array.from({ length: 6 }, (_, at) => `## Part ${at + 1}\n\n${PARAGRAPH}\n\n${PARAGRAPH}`).join('\n\n'));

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
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/The ledger`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p').first(), 'the article, written in place');
    return page;
  };
  /** Somebody's way of reading, kept with the account and worn by the page as it hears of it. */
  const reading = async (on, setting) => {
    await on.evaluate((setting) => fetch('/api/appearance', { method: 'PUT', headers: { 'content-type': 'application/json', 'x-page-key': localStorage.getItem('page-key') ?? '' }, body: JSON.stringify(setting) }), setting);
    await on.waitForFunction((page) => (document.documentElement.dataset.readPage ?? 'unset') === (page ?? 'unset'), setting.page ?? null);
    await on.waitForFunction((hidden) => (document.querySelector('.topic-article-contents nav.contents') === null) === hidden, setting.contents === 'hidden');
  };
  /** Writing in the article: the caret in its first paragraph, the head held with its tools. */
  const writing = async (on) => {
    await on.locator('.topic-post .ProseMirror p').first().click();
    await shown(on.locator('.topic-page-head.is-writing'), 'the head held with its tools while she writes');
  };
  // The line's box and the column's text, once what moved has been laid out and the line placed after it.
  const boxes = (on) =>
    on.evaluate(
      () =>
        new Promise((done) =>
          requestAnimationFrame(() =>
            requestAnimationFrame(() => {
              const tools = document.querySelector('.topic-editing-tools').getBoundingClientRect();
              const row = document.querySelector('.topic-page .topic-top:not([hidden])')?.getBoundingClientRect();
              const main = document.querySelector('.topic-article-main');
              const box = main.getBoundingClientRect();
              const style = getComputedStyle(main);
              const left = box.left + parseFloat(style.paddingLeft);
              const right = box.right - parseFloat(style.paddingRight);
              // The row of tools itself, its line under it reaching `--tools-reach` past each end, and what is on it.
              const folded = document.querySelector('.topic-editing-tools > .tools-folded');
              const reach = parseFloat(getComputedStyle(document.querySelector('.topic-page-head')).getPropertyValue('--tools-reach')) || 0;
              const bar = folded.getBoundingClientRect();
              const on = [...folded.children].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 0);
              const held = { left: Math.min(...on.map((one) => one.left)), right: Math.max(...on.map((one) => one.right)) };
              done({ tools: { left: tools.left, right: tools.right, top: tools.top, bottom: tools.bottom }, row: row ? { top: row.top, bottom: row.bottom } : null, column: { left, right }, bar: { left: bar.left + reach, right: bar.right - reach }, held, dropped: Number(folded.dataset.dropped) });
            }),
          ),
        ),
    );
  // A row of their own under the top row since the title is the end of the page's path (card 848): beginning where the
  // column's text begins and over it alone, never over the Contents.
  // Held under the top row while the document has the keyboard; with the drawer open it has not, and the row is where the
  // page put it, over the column all the same (`held` false).
  // Where every tool fits, the bar stands centred over the column's text (card 959: its middle within a pixel of the
  // text's); where some fold under "…", it fills from where the text begins. Either way the line under it is as wide as
  // what is on it (card 923).
  const folds = [];
  const over = async (on, what, held = true) => {
    const { tools, row, column, bar, held: on_, dropped } = await boxes(on);
    folds.push(dropped);
    const under = !held || (row !== null && tools.top >= row.bottom - 0.5);
    expect(`the tools a row of their own${held ? ' under the top row' : ''}, over the column ${what}: tools ${JSON.stringify(tools)}, top row ${JSON.stringify(row)}, column ${JSON.stringify(column)}`, under && Math.abs(tools.left - column.left) <= 24 && tools.right <= column.right + 1.5);
    const middle = (bar.left + bar.right) / 2 - (column.left + column.right) / 2;
    if (dropped === 0) expect(`the bar's middle on the middle of the column's text ${what}, got ${middle.toFixed(2)} px off: bar ${JSON.stringify(bar)}, column ${JSON.stringify(column)}`, Math.abs(middle) <= 1);
    else expect(`the bar, some of its tools under "…", filling from where the text begins ${what}: bar ${JSON.stringify(bar)}, the room ${JSON.stringify(tools)}`, Math.abs(bar.left - tools.left) <= 1);
    expect(`the line under the tools as wide as what is on it ${what}: bar ${JSON.stringify(bar)}, on it ${JSON.stringify(on_)}`, Math.abs(bar.left - on_.left) <= 1 && Math.abs(bar.right - on_.right) <= 1);
  };

  const page = await signedIn({ viewport: { width: 1600, height: 900 } });
  await writing(page);
  await over(page, 'with nothing chosen');
  await page.screenshot({ path: `${out}/toolsline-01-usual${looked}.png` });
  // Each tool says what it is where it is pointed at, its keys with it, and the caret stays in the article.
  const each = page.locator('.topic-editing-tools button');
  const said = [];
  for (let nth = 0; nth < (await each.count()); nth += 1) {
    const tool = each.nth(nth);
    const name = (await tool.getAttribute('aria-label')) ?? (await tool.innerText()).trim();
    await tool.hover();
    const tip = page.locator('.tip-said');
    await shown(tip, `a tip on ${name}`);
    said.push((await tip.innerText()).trim());
    await page.mouse.move(5, 500);
    await tip.waitFor({ state: 'detached' });
  }
  for (const name of ['Bold', 'Italic', 'Underline', 'Strikethrough', 'Numbered list', 'Bulleted list', 'Quotation', 'Code', 'Block of code', 'Text, or a heading', 'Comment on']) if (!said.some((one) => one.startsWith(name))) throw new Error(`expected a tip for ${name}, got ${said.join(' | ')}`);
  if (new Set(said).size !== said.length) throw new Error(`expected each tool's tip to be its own, got ${said.join(' | ')}`);
  const LAYOUTS = [
    ['at the left', { page: 'left' }],
    ['centred', { page: 'centred' }],
    ['at full width', { page: 'full' }],
    ['with nothing chosen again', {}],
  ];
  for (const [what, setting] of LAYOUTS) {
    for (const contents of ['shown', 'hidden']) {
      await reading(page, { ...setting, contents });
      await writing(page);
      await over(page, `${what}, its Contents ${contents}`);
    }
  }
  await reading(page, { page: 'centred', contents: 'shown' });
  await writing(page);
  await page.screenshot({ path: `${out}/toolsline-02-centred${looked}.png` });

  // Held as the page scrolls while she writes: the top row (where it is, Follow, Aa, the gear) at the top of the page,
  // and the head with its tools right under it.
  await page.locator('.topic-post .ProseMirror p').nth(8).click();
  await page.mouse.wheel(0, 900);
  await page.waitForFunction(() => {
    const row = document.querySelector('.topic-top')?.getBoundingClientRect();
    const gear = document.querySelector('.topic-top .topic-drawer-open')?.getBoundingClientRect();
    const head = document.querySelector('.topic-page-head.is-writing')?.getBoundingClientRect();
    const view = document.querySelector('.view')?.getBoundingClientRect();
    const scrolled = document.querySelector('.view').scrollTop + document.querySelector('.topic-page').scrollTop > 300;
    return row && gear && head && view && scrolled && Math.abs(row.top - view.top) < 2 && gear.top >= view.top - 0.5 && Math.abs(head.top - row.bottom) < 2;
  });
  await over(page, 'held under the top row, at the top of the page');
  await page.screenshot({ path: `${out}/toolsline-03-held${looked}.png` });

  // With the drawer open over the page.
  await page.locator('.topic-top .topic-drawer-open').click();
  await page.locator('.drawer[data-rest]').waitFor();
  await over(page, 'with the drawer open', false);
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // Narrower, in the largest text the client offers (put on the page as `wearing.ts` puts a look on): the column too
  // narrow for every tool, some under "…".
  await page.setViewportSize({ width: 780, height: 900 });
  await reading(page, { page: 'centred', contents: 'shown' });
  await writing(page);
  await page.evaluate(() => document.documentElement.style.setProperty('--size', '1.2'));
  await page.waitForFunction(() => Number(document.querySelector('.topic-editing-tools > .tools-folded')?.dataset.dropped) > 0);
  await over(page, 'at 780 px in the largest text');
  await page.screenshot({ path: `${out}/toolsline-04-narrow${looked}.png` });
  expect(`a page where every tool fits and one where some fold, got ${JSON.stringify(folds)}`, folds.includes(0) && folds.some((one) => one > 0));

  // ── At a phone's width: at the head's left, as it always was ────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.locator('.topic-post .ProseMirror p').first().tap();
  await shown(phone.locator('.topic-page-head.is-writing'), 'on a phone, the head held with its tools');
  const [tools, head] = await phone.evaluate(() => [document.querySelector('.topic-editing-tools').getBoundingClientRect().left, document.querySelector('.topic-page-head').getBoundingClientRect().left + parseFloat(getComputedStyle(document.querySelector('.topic-page-head')).paddingLeft)]);
  expect(`on a phone, the tools at the head's left, got ${tools} for ${head}`, Math.abs(tools - head) <= 1.5);
  const sideways = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways on a phone, got ${sideways}`, sideways <= 0);
  await phone.screenshot({ path: `${out}/toolsline-05-phone${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/toolsline-failed${looked}.png` }).catch(() => undefined);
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
