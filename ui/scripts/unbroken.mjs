// No word broken inside where a column or a chip is narrow (cards 1175 and 1181; the owner, 2026-12-08: a page's table
// read 'bigleagues-' on one line and '41' on the next while its wide columns had room, and a product's Tags stood
// 'josep / h', 'landsca / pe', each tag's words spilling out of its chip).
//
//   DAEMON=../target/debug/factory node scripts/unbroken.mjs [out-dir]
//
// A page, Contracts, has a table as the contracts page's: a narrow first column of card ids, links and code (each with a
// hyphen a line could break at) beside two columns of long sentences. At 1280 and at a phone's 390 across: no word of
// any cell is broken over lines, and every link's, card's and code's text is on one line; the prose columns wrap
// instead, and the page never scrolls across (`unbroken-1-table-<width>-<scheme>.png`).
// Shop's products have Tags, a list: a row with fifteen tags of several words each and one longer than any column. Its
// tab at 1280 and 390, the row opened in the drawer from its table at 1280, and the table's own line: every chip's words
// on one line inside its chip's box; one longer than its room cut with an ellipsis, its whole words its title, and at
// least one so cut; one whole with no title (card 1199: a word nothing describes says nothing more than itself); in the
// row's properties the chips wrapping as wholes onto lines of their own, none past its column and none over another
// (`unbroken-2-tags-<where>-<width>-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `unbroken-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const TABLES = blueprint({
  name: 'products',
  holds: ['projects', 'records'],
  steps: [{ key: 'products', do: 'collection.ensure', with: { name: 'products', fields: { title: { type: 'text', required: true }, tags: { type: 'list' } }, views: { rows: { kind: 'table' } } } }],
});
const TAGS = [
  'joseph wright of derby',
  'italian landscape',
  'mountain lake print',
  'european travel art',
  'romantic era painting',
  'evening light',
  'lake como',
  'framed art print',
  'gift for travellers',
  'vintage poster',
  'alpine scenery',
  'oil on canvas',
  'museum quality',
  'wall decor',
  'a tag that is longer than any column it could be drawn in on a desk or on a phone whole',
];
const PAGE = [
  'What each answer does to the cards that asked it.',
  '',
  '| Cards | What happens on each answer | Why it is so |',
  '|---|---|---|',
  '| bigleagues-41 | The answer is written to the contract’s table, and the card that asked is moved to review with its reviewer told by name in the project’s channel. | So that nobody reads an answer that is no longer the one the contract holds, and the reviewer sees it at once. |',
  '| bigleagues-42 to bigleagues-46 | Each is sent back with what the reviewer said, a comment each, and its worker takes it up on its next turn without being asked again. | The worker needs the reviewer’s own words, not a summary of them, to do the work again. |',
  '| [bigleagues-47](http://127.0.0.1:9/cards/bigleagues-47) | `match-v5` is read again for the 1,250,000 rows of the season, and the table is filled from what it says, a window at a time. | The rows are too many to be read at once by anything that also answers people. |',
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
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'products', '--project', 'shop');
  await cli('record', 'add', 'shop', 'products', 'title=Lake at evening', `tags=${TAGS.join(',')}`);
  const id = 'shop-products-1';
  const held = JSON.parse((await cli('record', 'show', id, '--json')).stdout).data ?? {};
  if (JSON.stringify(held.tags) !== JSON.stringify(TAGS)) throw new Error(`expected the row to hold its fifteen tags, got ${JSON.stringify(held)}`);
  await cli('page', 'make', 'Contracts', '--body', PAGE, '--json');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  // What is not as it should be, said together once every place is seen and its picture taken.
  const missed = [];
  // How many chips were found cut, over every place looked at: the long tag is, somewhere, or its title was never held.
  let cutSeen = 0;
  const miss = (what, ok) => ok || missed.push(what);
  const opened = async (width, at) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await page.setViewportSize({ width, height: 900 });
    await page.goto(at);
    return page;
  };

  /** Each word of the page's table broken over lines, and each link, card or code in it on more than one line. */
  const tableBroken = (page) =>
    page.evaluate(() => {
      const linesOf = (range) => new Set([...range.getClientRects()].filter((one) => one.width > 0 && one.height > 0).map((one) => Math.round(one.top))).size;
      const words = [];
      for (const cell of document.querySelectorAll('.topic-page .prose-table :is(th, td)')) {
        const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          for (const word of node.data.matchAll(/\S+/g)) {
            const range = document.createRange();
            range.setStart(node, word.index);
            range.setEnd(node, word.index + word[0].length);
            if (linesOf(range) > 1) words.push(word[0]);
          }
        }
      }
      const marks = [...document.querySelectorAll('.topic-page .prose-table td :is(a, .card-link, code)')];
      const tall = marks.filter((one) => {
        const range = document.createRange();
        range.selectNodeContents(one);
        return linesOf(range) > 1;
      });
      return { words, marks: marks.length, tall: tall.map((one) => one.textContent) };
    });

  /** Each chip under `scope`: its words on one line inside its box, or cut with an ellipsis and whole in its title; and, where `column`, within its property's column, on lines of their own, none over another. */
  const chipsOf = (page, scope, column) =>
    page.evaluate(
      ([scope, column]) => {
        const chips = [...document.querySelectorAll(`${scope} .tag`)];
        const wrong = [];
        let cut = 0;
        const boxes = chips.map((chip) => chip.getBoundingClientRect());
        chips.forEach((chip, at) => {
          const box = boxes[at];
          // Its words' own rectangles, a line each, and not those of the parts that hold them.
          const rects = [];
          const walker = document.createTreeWalker(chip, NodeFilter.SHOW_TEXT);
          for (let node = walker.nextNode(); node; node = walker.nextNode()) {
            const range = document.createRange();
            range.selectNodeContents(node);
            rects.push(...[...range.getClientRects()].filter((one) => one.width > 0 && one.height > 0));
          }
          const tops = new Set(rects.map((one) => Math.round(one.top)));
          const words = chip.textContent.trim();
          if (tops.size !== 1) wrong.push(`"${words}" over ${tops.size} lines`);
          if (rects.some((one) => one.top < box.top - 1 || one.bottom > box.bottom + 1)) wrong.push(`"${words}" spilling above or below its chip`);
          // Wider than the chip, its words are cut with an ellipsis where they are held, and whole in its title.
          const holder = chip.querySelector('.tag-words') ?? chip;
          const isCut = holder.scrollWidth > holder.clientWidth + 1;
          if (isCut) cut += 1;
          if (isCut && (getComputedStyle(holder).textOverflow !== 'ellipsis' || !(chip.getAttribute('title') ?? '').includes(words))) wrong.push(`"${words}" cut with no ellipsis or no title`);
          // Whole, a tag nothing describes says nothing more than itself (card 1199): its words are its title only where cut.
          if (holder.scrollWidth <= holder.clientWidth && chip.hasAttribute('title')) wrong.push(`"${words}" whole and titled "${chip.getAttribute('title')}"`);
          if (column) {
            const room = chip.closest('dd').getBoundingClientRect();
            if (box.right > room.right + 0.5 || box.left < room.left - 0.5) wrong.push(`"${words}" past its column`);
          }
        });
        if (column) {
          for (let one = 0; one < boxes.length; one += 1)
            for (let other = one + 1; other < boxes.length; other += 1) {
              const [a, b] = [boxes[one], boxes[other]];
              if (a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5) wrong.push(`"${chips[one].textContent}" over "${chips[other].textContent}"`);
            }
        }
        return { count: chips.length, lines: new Set(boxes.map((box) => Math.round(box.top))).size, wrong, cut };
      },
      [scope, column],
    );

  for (const width of [1280, 390]) {
    // ── The page's table ───────────────────────────────────────────────
    const page = await opened(width, `${url}/topic/Contracts`);
    // The table as the page shows it: the editor draws it again once it has read the page, so its frame is asked for as shown.
    const shownFrame = page.locator('.topic-page .prose-table-frame:visible', { hasText: 'bigleagues-42' }).first();
    let frame = null;
    for (let tries = 0; !frame; tries += 1) {
      if (tries > 50) throw new Error(`expected the page's table shown at ${width}`);
      await shownFrame.waitFor();
      frame = await shownFrame.boundingBox();
    }
    await page.screenshot({ path: `${out}/unbroken-1-table-${width}-${scheme}.png`, clip: { x: Math.max(0, frame.x - 8), y: Math.max(0, frame.y - 8), width: Math.min(width - Math.max(0, frame.x - 8), frame.width + 16), height: frame.height + 16 } });
    const broken = await tableBroken(page);
    miss(`the table's links, cards and code (${broken.marks}) each on one line at ${width}, got ${JSON.stringify(broken.tall)}`, broken.marks >= 2 && broken.tall.length === 0);
    miss(`no word of the table broken over lines at ${width}, got ${JSON.stringify(broken.words)}`, broken.words.length === 0);
    // Wider than its room, the table would scroll across in its own box: the page never does.
    const across = await page.evaluate(() => document.scrollingElement.scrollWidth - window.innerWidth);
    miss(`the page not scrolling across at ${width}, got ${across} px past the window`, across <= 0);

    // ── A row's tags, in its tab ───────────────────────────────────────
    await page.goto(`${url}/shop/products/${id}`);
    const tags = page.locator('.row-tab .row-props [data-prop="tags"]');
    await tags.locator('.tag', { hasText: 'joseph wright of derby' }).waitFor();
    await page.screenshot({ path: `${out}/unbroken-2-tags-tab-${width}-${scheme}.png`, fullPage: width === 390 });
    const tab = await chipsOf(page, '.row-tab .row-props [data-prop="tags"]', true);
    miss(`the tab's fifteen chips at ${width}, got ${tab.count}`, tab.count === TAGS.length);
    miss(`the tab's chips wrapping as wholes onto lines of their own at ${width}, got ${tab.lines} lines`, tab.lines > 1);
    miss(`every chip of the tab whole inside its box at ${width}, got ${tab.wrong.join('; ')}`, tab.wrong.length === 0);
    cutSeen += tab.cut;

    if (width === 1280) {
      // ── In the drawer over its table, and the table's own line ─────────
      await page.goto(`${url}/shop/products`);
      const line = page.locator('table.grid tr[data-row]', { hasText: 'Lake at evening' });
      await line.locator('.tag').first().waitFor();
      const cells = await chipsOf(page, 'table.grid tr[data-row]', false);
      miss(`every chip of the table's line on one line inside its box, got ${cells.wrong.join('; ')}`, cells.count > 0 && cells.wrong.length === 0);
      cutSeen += cells.cut;
      await line.hover();
      await line.locator('.grid-open').click();
      const drawer = drawerAtRest(page);
      await drawer.locator('.row-props [data-prop="tags"] .tag', { hasText: 'museum quality' }).waitFor();
      await page.screenshot({ path: `${out}/unbroken-2-tags-drawer-${width}-${scheme}.png` });
      const beside = await chipsOf(page, '.drawer .row-props [data-prop="tags"]', true);
      miss(`the drawer's chips wrapping as wholes, got ${beside.lines} lines`, beside.count === TAGS.length && beside.lines > 1);
      miss(`every chip of the drawer whole inside its box, got ${beside.wrong.join('; ')}`, beside.wrong.length === 0);
      cutSeen += beside.cut;
    }
    await page.context().close();
  }
  miss(`the long tag cut with an ellipsis somewhere, so that its title is held, got ${cutSeen} chips cut`, cutSeen > 0);
  if (missed.length) throw new Error(`expected ${missed.join('\n  and ')}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  console.log("unbroken: no word of a page's table broken and its links, cards and code each on one line, and a row's fifteen tags each whole on one line in its chip, wrapping as wholes, in its tab, its drawer and its table, at 1280 and 390");
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/unbroken-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
