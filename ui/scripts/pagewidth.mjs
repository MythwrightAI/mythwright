// Where a page's reading column stands: Left, Centred or Full width, chosen
// from For you in the Design panel at the head of a page that is read (card
// 1221; Aa's menu before)
// (`views/appearance.tsx`, `page` in `appearance.ts`, `appearance.css`).
//
//   DAEMON=../target/debug/factory node scripts/pagewidth.mjs [out-dir]
//
// Ada opens a long topic, with its Contents at the left of its text, at a
// wide window. Nothing chosen, each page as it always was: the menu
// chooses none of the three, the Contents at the page's left and the
// column beside them, and a library's document, a page as every page is
// (card 735), at its page's left too.
// Centred: the column's middle at the page's
// middle, the Contents just at its left and the title line over them; the
// top row (its path and its buttons) still the page's width. The drawer
// opened and put away moves nothing under it: every frame drawn while it
// slides has the column where it was. With a comment on its words the
// column stands as far left as leaves the card its room at its right, the
// card beside it and over none of it. Full width: the column as wide as
// the page less the Contents. What is chosen is kept with the account: the
// page read again wears it. A library's document: its column at its page's
// left, in its middle when Centred, across it at Full width. At a phone's width the three
// read the same, box for box. Nothing scrolls sideways anywhere. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pagewidth-data');
const home = join(out, 'pagewidth-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const PARAGRAPH =
  'A ledger of quinces is kept by the season, each crate weighed as it comes in and again as it goes out, so that what was lost between the two is known by the week and not guessed at by the year. ' +
  'Whoever keeps it writes the weight, the grower, the day and the shed, and nothing else.';
const BODY = ['## How it is kept', PARAGRAPH, '## Who keeps it', PARAGRAPH, '## What it is for', PARAGRAPH, '## When it is read', PARAGRAPH].join('\n\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'welcome.md'), `# Welcome\n\n${PARAGRAPH}\n\n${PARAGRAPH}\n`);
  await cli('apply', 'std/docs', '--project', 'shop');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'The quince ledger', '--body', BODY, '--json')).stdout).id;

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
    await page.goto(`${url}/topic/The quince ledger`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator(ARTICLE, { hasText: 'quinces' }).first(), 'the article');
    return page;
  };
  const ARTICLE = '.topic-post :is(.ProseMirror, .topic-doc-read) p';
  const near = (one, other, by = 1.5) => Math.abs(one - other) <= by;
  const box = async (on, selector) => {
    const found = await on.locator(selector).first().boundingBox();
    if (!found) throw new Error(`expected ${selector} drawn`);
    return { ...found, right: found.x + found.width, middle: found.x + found.width / 2 };
  };
  // The page's width: the topic's own box, which is the room it has beside the side panel.
  const PAGE = '.topic-page';
  const MAIN = '.topic-article-main';
  const CONTENTS = '.topic-article-contents';
  // Aa's Page is For you's in the Design panel (card 1221): chosen there, and the panel put away by its keys.
  const FOR_YOU = '.design-part[data-part="For you"]';
  const choose = async (on, name, word) => {
    const button = on.locator('.topic-top, .view-head').getByRole('button', { name: 'Design', exact: true }).first();
    await button.click();
    await on.locator(FOR_YOU).getByRole('radio', { name, exact: true }).click();
    await on.waitForFunction((word) => (document.documentElement.dataset.readPage ?? 'left') === word, word);
    await on.keyboard.press('Alt+Shift+B');
    await on.locator('.design-pane').waitFor({ state: 'detached' });
  };
  const noSideways = async (on, what) => {
    const sideways = await on.evaluate(() => Math.max(document.documentElement.scrollWidth - window.innerWidth, ...[...document.querySelectorAll('.topic-page, .doc-body, .view')].map((one) => one.scrollWidth - one.clientWidth)));
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };
  /** The top row the page's width, its path at its left and its buttons at its right, however the column stands. */
  const topRow = async (on, what) => {
    const [page, top] = [await box(on, PAGE), await box(on, '.topic-top')];
    expect(`the top row the page's width ${what}: page ${JSON.stringify(page)}, row ${JSON.stringify(top)}`, near(top.x, page.x) && near(top.width, page.width, 16));
  };

  /** A library's document, a page as every page is (card 735). */
  const DOC_PAGE = '.topic-page[data-file="docs/welcome.md"]';
  /** A library's document, opened from the side panel. */
  const openDocument = async (on) => {
    const rail = on.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await on.getByRole('navigation', { name: 'Resources', exact: true }).waitFor();
    await unfoldAll(on);
    await on.locator('.nav [data-project]').getByRole('button', { name: 'Docs', exact: true }).click();
    // In a tab of its own, as Ctrl opens it: a press alone peeks at it in the drawer (card 872, docpeek.mjs).
    await on.locator('.library-line', { hasText: 'Welcome' }).locator('.rows-line').click({ modifiers: ['Control'] });
    await shown(on.locator(`${DOC_PAGE} .topic-post .ProseMirror`, { hasText: 'quinces' }), 'the document, a page');
  };

  // ── Left, as it always was ──────────────────────────────────────────────
  const page = await signedIn({ viewport: { width: 1920, height: 1000 } });
  await sideSettled(page);
  await shown(page.locator(`${CONTENTS} nav.contents`), 'the Contents beside a long article');
  expect('nothing chosen to put nothing on the page', (await page.evaluate(() => document.documentElement.dataset.readPage)) === undefined);
  // Nothing chosen: For you says none of the three, and a library's document is in the middle of its page, as it was.
  await page.locator('.topic-top').getByRole('button', { name: 'Design', exact: true }).click();
  const offered = page.locator(FOR_YOU).getByRole('radiogroup', { name: 'Page' }).getByRole('radio');
  expect('For you to offer Left, Centred and Full width', (await offered.allInnerTexts()).join('|') === 'Left|Centred|Full width');
  expect('none of them chosen until one is', (await page.locator(FOR_YOU).getByRole('radiogroup', { name: 'Page' }).locator('[aria-checked="true"]').count()) === 0);
  await page.keyboard.press('Alt+Shift+B');
  await page.locator('.design-pane').waitFor({ state: 'detached' });
  {
    const other = await signedIn({ viewport: { width: 1920, height: 1000 } });
    await openDocument(other);
    const [sheet, text] = [await box(other, DOC_PAGE), await box(other, `${DOC_PAGE} ${MAIN}`)];
    expect(`a document, nothing chosen, at its page's left as every page is (${sheet.x}), got ${text.x}`, near(text.x, sheet.x));
    await other.context().close();
    shownLast = page;
  }
  {
    const [at, main, contents, head] = [await box(page, PAGE), await box(page, MAIN), await box(page, CONTENTS), await box(page, '.topic-page-head')];
    expect(`Left: the Contents at the page's left, got ${contents.x} for ${at.x}`, near(contents.x, at.x));
    expect(`Left: the column just right of the Contents, got ${main.x} for ${contents.right}`, near(main.x, contents.right));
    expect(`Left: the title line over the Contents, got ${head.x}`, near(head.x, at.x));
    await topRow(page, 'at the left');
  }
  await page.screenshot({ path: `${out}/pagewidth-01-left${looked}.png` });

  // ── Centred ─────────────────────────────────────────────────────────────
  await choose(page, 'Centred', 'centred');
  const centred = await box(page, MAIN);
  {
    const [at, contents, head] = [await box(page, PAGE), await box(page, CONTENTS), await box(page, '.topic-page-head')];
    expect(`Centred: the column's middle at the page's (${at.middle}), got ${centred.middle}`, near(centred.middle, at.middle));
    expect(`Centred: the column its measure, got ${centred.width}`, near(centred.width, 760));
    expect(`Centred: the Contents just at its left, got ${contents.right} for ${centred.x}`, near(contents.right, centred.x));
    expect(`Centred: the title line over the Contents, got ${head.x} for ${contents.x}`, near(head.x, contents.x));
    await topRow(page, 'centred');
    await noSideways(page, 'centred');
  }
  await page.screenshot({ path: `${out}/pagewidth-02-centred${looked}.png` });

  // ── The drawer opened and put away: every frame with the column where it was ──
  const framed = async (act, settled, what) => {
    await page.evaluate(() => {
      window.__columns = [];
      const take = () => {
        const main = document.querySelector('.topic-article-main')?.getBoundingClientRect();
        if (main) window.__columns.push([main.left, main.width]);
        window.__taking = requestAnimationFrame(take);
      };
      take();
    });
    await act();
    await settled();
    // Some frames after it settled, taken as the page draws them.
    await page.evaluate(() => new Promise((done) => { let left = 6; const step = () => (--left ? requestAnimationFrame(step) : done()); requestAnimationFrame(step); }));
    const frames = await page.evaluate(() => {
      cancelAnimationFrame(window.__taking);
      return window.__columns;
    });
    expect(`frames taken ${what}`, frames.length >= 3);
    const moved = frames.filter(([left, width]) => !near(left, centred.x) || !near(width, centred.width));
    expect(`every frame ${what} to have the column at ${centred.x}, ${centred.width} wide; ${moved.length} of ${frames.length} did not: ${JSON.stringify(moved.slice(0, 4))}`, moved.length === 0);
  };
  // Frames taken while `act` happens: the column is in at most two places, where it was and where it settles, and the
  // last frame is where it settled (a jump, never a drift).
  const movedOnce = async (act, settled, what) => {
    await page.evaluate(() => {
      window.__columns = [];
      const take = () => {
        const main = document.querySelector('.topic-article-main')?.getBoundingClientRect();
        if (main) window.__columns.push([Math.round(main.left), Math.round(main.width)]);
        window.__taking = requestAnimationFrame(take);
      };
      take();
    });
    await act();
    await settled();
    await page.evaluate(() => new Promise((done) => { let left = 6; const step = () => (--left ? requestAnimationFrame(step) : done()); requestAnimationFrame(step); }));
    const frames = await page.evaluate(() => {
      cancelAnimationFrame(window.__taking);
      return window.__columns;
    });
    expect(`frames taken ${what}`, frames.length >= 3);
    const places = [...new Set(frames.map((one) => one.join(',')))];
    expect(`the column ${what} in at most two places (where it was, where it settled), got ${places.join(' | ')}`, places.length <= 2);
    expect(`the column ${what} ending where it settled`, places.at(-1) === frames.at(-1).join(','));
  };
  const gear = page.locator('.topic-top .topic-drawer-open');
  // The drawer is attached (card 867): the page narrows beside it at once and its column moves once to its new place,
  // never drifting frame by frame while the drawer slides.
  await movedOnce(
    () => gear.click(),
    () => page.locator('.drawer[data-rest]').waitFor(),
    'while the drawer opens',
  );
  await shown(page.locator('.topic-drawer'), 'the drawer open');
  const drawerLeft = await page.locator('.drawer[data-rest]').evaluate((one) => one.getBoundingClientRect().left);
  expect('the column beside the drawer with the drawer open, not under it', (await box(page, MAIN)).right <= drawerLeft + 1);
  await page.screenshot({ path: `${out}/pagewidth-03-centred-drawer${looked}.png` });
  // Put away by Escape, as a drawer is: it lies over the gear that opened it.
  await movedOnce(
    () => page.keyboard.press('Escape'),
    () => page.locator('.drawer, .drawer-leaving').waitFor({ state: 'detached' }),
    'while the drawer is put away',
  );
  expect('the column back where it was with the drawer away', near((await box(page, MAIN)).middle, centred.middle));

  // A card in the margin is placed in the frame after the column it stands beside moved: what is asked of where it is
  // is asked once it stands beside the column as it is now, by their boxes.
  const cardPlaced = (what) =>
    page
      .waitForFunction(
        () => {
          const card = document.querySelector('.topic-margin-card')?.getBoundingClientRect();
          const main = document.querySelector('.topic-article-main')?.getBoundingClientRect();
          return card && main && card.width > 0 && card.left >= main.right - 20 && card.left <= main.right + 40;
        },
        null,
        { timeout: 10000 },
      )
      .catch(() => {
        throw new Error(`expected the card placed beside the column ${what}`);
      });

  // ── A comment on its words: room for its card at the column's right ─────
  await cli('record', 'comment', topic, '--on', 'each crate weighed', '--under', 'How it is kept', 'By whom is each crate weighed?');
  await shown(page.locator('.topic-margin-card .comment', { hasText: 'By whom' }), 'its card in the margin');
  await cardPlaced('with a card');
  {
    const [at, main, beside] = [await box(page, PAGE), await box(page, MAIN), await box(page, '.topic-margin-card')];
    expect(`with a card: the column no further right than leaves the card its room, got ${main.right} in ${at.right}`, main.right + 320 <= at.right + 1.5);
    expect(`with a card: the card at the column's right and over none of it, got ${beside.x} for ${main.right}`, beside.x >= main.right - 20 && beside.right <= at.right);
    expect(`with a card: the column no narrower, got ${main.width}`, near(main.width, 760));
    await noSideways(page, 'centred, with a card');
  }
  await page.screenshot({ path: `${out}/pagewidth-04-centred-card${looked}.png` });

  // ── Full width ──────────────────────────────────────────────────────────
  await choose(page, 'Full width', 'full');
  await cardPlaced('at full width');
  {
    const [at, main, contents] = [await box(page, PAGE), await box(page, MAIN), await box(page, CONTENTS)];
    expect(`Full width: the Contents at the page's left, got ${contents.x}`, near(contents.x, at.x));
    expect(`Full width: the column from the Contents to a card's room at the right, got ${main.x}..${main.right} in ${at.x}..${at.right}`, near(main.x, contents.right) && near(main.right, at.right - 320, 2));
    const card = await box(page, '.topic-margin-card');
    expect(`Full width: the card beside it, got ${card.x} for ${main.right}`, card.x >= main.right - 20 && card.right <= at.right);
    await topRow(page, 'at full width');
    await noSideways(page, 'at full width');
  }
  await page.screenshot({ path: `${out}/pagewidth-05-full${looked}.png` });

  // ── Kept with the account: read again, as chosen ────────────────────────
  await choose(page, 'Centred', 'centred');
  await page.reload();
  await shown(page.locator(ARTICLE, { hasText: 'quinces' }).first(), 'the article read again');
  expect('the page read again centred', (await page.evaluate(() => document.documentElement.dataset.readPage)) === 'centred');
  const kept = await page.evaluate(async () => (await fetch('/api/appearance', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json());
  expect(`the account to keep it, got ${JSON.stringify(kept)}`, kept.appearance?.page === 'centred');

  // ── A library's document ────────────────────────────────────────────────
  await openDocument(page);
  const docAt = async (on = page) => ({ sheet: await box(on, DOC_PAGE), text: await box(on, `${DOC_PAGE} ${MAIN}`) });
  {
    const { sheet, text } = await docAt();
    expect(`a document centred: its column's middle at its page's (${sheet.middle}), got ${text.middle}`, near(text.middle, sheet.middle));
    expect(`a document centred, its measure, got ${text.width}`, near(text.width, 760));
  }
  await page.screenshot({ path: `${out}/pagewidth-06-document-centred${looked}.png` });
  await choose(page, 'Left', 'left');
  {
    const { sheet, text } = await docAt();
    expect(`a document at the left: its column at its page's left, got ${text.x} for ${sheet.x}`, near(text.x, sheet.x));
  }
  await choose(page, 'Full width', 'full');
  {
    const { sheet, text } = await docAt();
    expect(`a document at full width: its column across its page, got ${text.width} of ${sheet.width}`, text.width > 1000 && text.right <= sheet.right + 0.5);
    await noSideways(page, 'on a document at full width');
  }
  await page.screenshot({ path: `${out}/pagewidth-07-document-full${looked}.png` });
  await choose(page, 'Left', 'left');

  // ── At a phone's width the three read the same ──────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const laidOut = () => phone.evaluate(() => ['.topic-top', '.topic-page-head', '.topic-article-main', '.topic-post .ProseMirror'].map((one) => {
    const at = document.querySelector(one)?.getBoundingClientRect();
    return at ? [one, Math.round(at.left), Math.round(at.width)] : [one, null];
  }));
  const left = await laidOut();
  for (const [name, word] of [['Centred', 'centred'], ['Full width', 'full']]) {
    await phone.evaluate((word) => fetch('/api/appearance', { method: 'PUT', headers: { 'content-type': 'application/json', 'x-page-key': localStorage.getItem('page-key') ?? '' }, body: JSON.stringify({ page: word }) }), word);
    await phone.waitForFunction((word) => document.documentElement.dataset.readPage === word, word);
    const now = await laidOut();
    expect(`at a phone's width ${name} to read as Left: ${JSON.stringify(left)} and ${JSON.stringify(now)}`, JSON.stringify(now) === JSON.stringify(left));
    await noSideways(phone, `at a phone's width, ${name}`);
    await phone.screenshot({ path: `${out}/pagewidth-08-phone-${word}${looked}.png` });
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/pagewidth-failed${looked}.png` }).catch(() => undefined);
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
