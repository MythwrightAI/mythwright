// The drawer beside a page (cards 1218 and 1215; the owner, 2026-12-09: "I want the drawer to still pop out and cover
// that top line but make the page a different background colour (maybe a lighter grey from the main page's black)...
// just make it so the setting/formatting buttons apply to the drawer page", and "the scrollbar looks awkward the way it
// pops up in the middle between the side view and the main view"). Days's library has Opening hours, long enough to
// scroll, and Price list. At 1280 across:
//
// - Opening hours in its own tab, its gear pressed: its Details rise to the workbench's top on a ground lighter than the
//   page's; the drawer's head is its first row, the » at its left and nothing of the page's in it. The page keeps its own
//   row (card 1241; the owner, 2026-12-09: "i think id like to see these right hand action buttons (Settings, pin, etc)
//   just get resized with the page its on rather than duplicated onto the sideview like that"): Source, Aa, Copy link,
//   Pin and the gear at the page's right edge, clear of the drawer, each pressed where it is drawn: Source shows the
//   page's Markdown, Aa's Text the page's size; the gear closes the drawer.
// - The library with Price list's line pressed: the document peeked at rises the same, on the same ground, its head the
//   », Open in new tab and its path, and at its right its own Source, Aa, Copy link, Pin and gear, while the library
//   keeps its own row in what is left in sight. Its Aa offers the Text of what is read in the drawer alone: chosen
//   larger, the page in the drawer reads larger and the library's does not.
// - At rest, neither the page's scroll bar nor the drawer's draws a thumb in the seam between them; the page's shows
//   while the pointer is over it.
//
// On a phone the drawer has the screen, as before (`linkrow.mjs`, `docpeek.mjs`).
//
//   DAEMON=../target/debug/factory node scripts/drawerseam.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (cards 1218, 1215, 1241) a library's document, long enough to scroll, in its own tab with its Details open at 1280:
// the drawer at the workbench's top, on a ground other than the page's, the » first in its head and nothing of the
// page's there; the page's Source, Design (Aa's place, card 1221), Copy link, Pin and gear in its own row at its
// right edge, clear of the drawer, each pressed where it is drawn; Source showing the page's Markdown and back,
// Design opening the panel, with no For you, the gear going back to the drawer's tabs, whose Details have For you
// first, Aa's whole menu, the page's (its Text read larger, then usual; card 1485), and then putting the drawer away; at rest neither scroll bar drawing a thumb in the
// seam and the page's showing as the pointer is over it. Another document peeked at beside the library: risen the
// same, the », Open in new tab and its path (its title whole), its own Source, Design (card 1218, Aa's place), Copy
// link, Pin and gear at the right, the library's row in the library, clear of the drawer; its Design's For you
// offering Text alone, which chosen larger reads larger in the drawer and not in the library, nothing put on the
// page's root; its gear opening it in a tab (`drawerseam-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { DRAWER_AT_REST, pageRowKept } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'drawerseam-data');
const home = join(out, 'drawerseam-home');
const scheme = process.env.SCHEME ?? 'dark';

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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Days');
  const docs = join(data, 'projects', 'days', 'docs');
  await mkdir(docs, { recursive: true });
  const weeks = Array.from({ length: 40 }, (_, nth) => `Week ${nth + 1}: as the week before, open from nine.`).join('\n\n');
  await writeFile(join(docs, 'hours.md'), `# Opening hours\n\nNine to five, most days.\n\n${weeks}\n`);
  await writeFile(join(docs, 'prices.md'), '# Price list\n\nMugs are ten each.\n');
  await cli('apply', 'std/docs', '--project', 'days');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const settled = () => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  const drawer = page.locator(DRAWER_AT_REST);
  const head = drawer.locator('.drawer-head');

  /** The drawer, its head and what is in it, the page beside it and its ground, each as boxes and colours. */
  const laid = () =>
    page.evaluate(() => {
      const box = (one) => (one ? one.getBoundingClientRect().toJSON() : null);
      const drawn = document.querySelector('.main > .drawer');
      const view = [...document.querySelectorAll('.panes .view:not([data-away])')].sort((a, b) => b.getBoundingClientRect().right - a.getBoundingClientRect().right)[0];
      const NAMES = [['away', /^Close$/], ['out', /^Open in new tab$/], ['source', /^Source$/], ['aa', /^(Appearance|Design)$/], ['link', /^Copy link$/], ['pin', /^(Pin|Unpin)$/], ['gear', /details/i]];
      /** Each button of `within` by what it is, its box, and whether it is pressed where it is drawn: what is under its middle is it. */
      const each = (within) =>
        Object.fromEntries(
          NAMES.map(([name, pattern]) => {
            const one = within ? [...within.querySelectorAll('button')].find((button) => pattern.test(button.getAttribute('aria-label') || button.textContent.trim())) : null;
            const at = box(one);
            const under = at && document.elementFromPoint(at.x + at.width / 2, at.y + at.height / 2);
            return [name, at && { ...at, pressed: Boolean(under && one.contains(under)) }];
          }),
        );
      const buttons = each(drawn.querySelector('.drawer-head'));
      return {
        drawer: box(drawn),
        head: box(drawn.querySelector('.drawer-head')),
        view: box(view),
        ground: { drawer: getComputedStyle(drawn).backgroundColor, page: getComputedStyle(view).backgroundColor },
        buttons,
        // The page's own row, in its top row (card 1241).
        inPage: each(view.querySelector('.page-top .topic-head-acts')),
      };
    });
  /** That the drawer rises to the workbench's top on a ground of its own, its » first in its head. */
  const risen = (at, what) => {
    const said = `${what}: ${JSON.stringify(at)}`;
    expect(`the drawer at the workbench's top, over the page's top row, ${said}`, Math.abs(at.drawer.top - at.view.top) <= 1);
    expect(`the drawer on a ground other than the page's, ${said}`, at.ground.drawer !== at.ground.page && !/rgba\(0, 0, 0, 0\)/.test(at.ground.drawer));
    expect(`the » first in its head, at its left, ${said}`, at.buttons.away && at.buttons.away.left - at.drawer.left <= 20 && at.buttons.away.pressed);
  };
  /** That each of the page's buttons is in its own row, at its right edge, clear of the drawer, pressed where it is drawn; and none in the drawer's head (card 1241). */
  const kept = (at, what) => {
    for (const name of ['source', 'aa', 'link', 'pin', 'gear']) {
      const one = at.inPage[name];
      expect(`${name} in the page's own row, inside the page and clear of the drawer, pressed where it is drawn, ${what}: ${JSON.stringify(at.inPage)}`, one && one.pressed && one.left >= at.view.left - 0.5 && one.right <= at.view.right + 0.5 && one.right <= at.drawer.left + 0.5);
      expect(`${name} not in the drawer's head, ${what}: ${JSON.stringify(at.buttons)}`, at.buttons[name] === null);
    }
    expect(`the page's gear at the page's right edge, ${what}: ${JSON.stringify(at)}`, at.view.right - at.inPage.gear.right <= 40);
  };
  /** That each of a peeked page's own buttons is in the drawer's head, at its right, pressed where it is drawn. */
  const carried = (at, what) => {
    for (const name of ['source', 'aa', 'link', 'pin', 'gear']) {
      const one = at.buttons[name];
      expect(`${name} in the drawer's head, at its right, pressed where it is drawn, ${what}: ${JSON.stringify(at.buttons)}`, one && one.pressed && one.top >= at.head.top - 0.5 && one.bottom <= at.head.bottom + 0.5 && one.left > at.buttons.away.right + 40);
    }
  };
  /** The size of the text of the page read in `where`. */
  const sizeIn = (where) => page.evaluate((selector) => parseFloat(getComputedStyle(document.querySelector(selector)).fontSize), where);

  // ---- a page's own Details: risen, the page keeping its own row, each acting on the page ----------------------------
  await page.goto(`${url}/days/docs/hours.md`);
  await page.locator('.topic-page .ProseMirror p', { hasText: 'Week 40' }).waitFor();
  await page.locator('.topic-top .topic-drawer-open').click();
  await drawer.locator('.topic-drawer').waitFor();
  await settled();
  await page.mouse.move(5, 850);
  let at = await laid();
  await page.screenshot({ path: join(out, `drawerseam-1-details-${scheme}.png`) });
  risen(at, 'its Details');
  kept(at, 'its Details');
  // ---- nothing standing in the seam while nothing is pointed at; a thumb as the pointer is over the page -------------
  const thumbs = () =>
    page.evaluate(() => {
      const colour = (one) => getComputedStyle(one).scrollbarColor;
      const view = document.querySelector('.topic-page').closest('.view');
      return { page: colour(view), drawer: colour(document.querySelector('.main > .drawer .drawer-body')), scrolls: view.scrollHeight > view.clientHeight };
    });
  /** Whether a scrollbar's colours (`scrollbar-color`, its thumb first) draw no thumb: transparent, or of no alpha. */
  const hidden = (colour) => {
    const thumb = /^(rgba?\([^)]*\)|[a-z]+)/.exec(colour ?? '')?.[1] ?? '';
    return thumb === 'transparent' || /^rgba\([^)]*,\s*0\)$/.test(thumb);
  };
  const rest = await thumbs();
  expect(`the page to scroll, and neither scroll bar drawn in the seam at rest, got ${JSON.stringify(rest)}`, rest.scrolls && hidden(rest.page) && hidden(rest.drawer));
  await page.mouse.move(at.view.left + at.view.width / 2, at.view.top + 300);
  expect(`the page's thumb as the pointer is over it, got ${JSON.stringify(await thumbs())}`, !hidden((await thumbs()).page));
  await page.mouse.move(5, 850);
  // Source, in the page's row, shows the page's Markdown, and back, the drawer still open.
  const row = page.locator('.view:not([data-away]) .page-top .topic-head-acts');
  await row.getByRole('button', { name: 'Source', exact: true }).click();
  await page.locator('.view:not([data-away]) .doc-source-body').waitFor();
  await row.getByRole('button', { name: 'Source', exact: true }).click();
  await page.locator('.view:not([data-away]) .doc-source-body').waitFor({ state: 'detached' });
  // Design, in the page's row where Aa was (card 1221), opens the page's Design panel in the drawer, for everybody, with
  // no For you in it (card 1485).
  const before = await sizeIn('.view:not([data-away]) .topic-page .ProseMirror p');
  await row.getByRole('button', { name: 'Design', exact: true }).click();
  const designPane = page.locator('.design-pane');
  await designPane.waitFor();
  expect('no For you in Design', (await designPane.locator('.design-part[data-part="For you"]').count()) === 0);
  // The gear, in the page's row, goes back to the drawer's tabs from the panel: Details, For you first in it, the whole
  // of Aa's, the page's, its Text read larger there.
  await row.locator('.topic-drawer-open').click();
  await designPane.waitFor({ state: 'detached' });
  const menu = page.locator('.topic-drawer[data-pane="details"] .design-part[data-part="For you"]');
  await menu.waitFor();
  expect('the drawer still open beside the page', (await page.locator('.main > .drawer').count()) === 1);
  const first = await page.locator('.topic-drawer .topic-details[role="tabpanel"] > section').first().getAttribute('aria-label');
  expect(`For you first in Details, got ${first}`, first === 'For you');
  expect('the whole of Aa offered for the page', (await menu.getByRole('radiogroup', { name: 'Width' }).count()) === 1);
  await menu.locator('[data-appearance^="text="]').last().click();
  await page.waitForFunction((was) => parseFloat(getComputedStyle(document.querySelector('.view:not([data-away]) .topic-page .ProseMirror p')).fontSize) > was, before);
  await menu.locator('[data-appearance="text=usual"]').click();
  await page.waitForFunction((was) => parseFloat(getComputedStyle(document.querySelector('.view:not([data-away]) .topic-page .ProseMirror p')).fontSize) === was, before);
  // And then puts the drawer away.
  await row.locator('.topic-drawer-open').click();
  await page.locator('.main > .drawer').waitFor({ state: 'detached' });

  // ---- a document peeked at beside its library: risen, its own buttons in its head, its Design its own --------------
  await page.goto(`${url}/days/docs`);
  await page.locator('.library-line', { hasText: 'Price list' }).locator('.rows-line').click();
  await drawer.locator('.drawer-head .topic-path-title', { hasText: 'Price list' }).waitFor();
  await drawer.locator('.doc-peek .ProseMirror p', { hasText: 'Mugs are ten each.' }).waitFor();
  await settled();
  await page.mouse.move(5, 850);
  at = await laid();
  await page.screenshot({ path: join(out, `drawerseam-2-peek-${scheme}.png`) });
  risen(at, 'a document peeked at');
  await pageRowKept(page, 'with a document peeked at beside the library');
  carried(at, 'a document peeked at');
  expect(`Open in new tab beside the », ${JSON.stringify(at.buttons)}`, at.buttons.out && at.buttons.out.left >= at.buttons.away.right - 0.5 && at.buttons.out.left - at.buttons.away.right <= 12);
  const path = await page.evaluate(() => {
    const title = document.querySelector('.drawer .drawer-head .topic-path-title');
    return { text: title.textContent, whole: title.scrollWidth <= title.clientWidth + 1, width: title.getBoundingClientRect().width };
  });
  expect(`its title read whole in its path, got ${JSON.stringify(path)}`, path.whole && path.text.includes('Price list'));
  const library = await page.evaluate(() => document.querySelectorAll('.view:not([data-away]) .view-head .head-acts button').length);
  expect(`the library keeping its own row in sight (${library} buttons)`, library > 0);
  const [peeked, beside] = [await sizeIn('.drawer .doc-peek .ProseMirror p'), await sizeIn('.view:not([data-away]) .library-line')];
  // Design, where the peek's Aa stood (card 1218, spec 1246): its For you is the Text of what is read in the drawer alone.
  await head.getByRole('button', { name: 'Design', exact: true }).click();
  const tools = page.getByRole('dialog', { name: 'Design' }).locator('.design-part[data-part="For you"]');
  await tools.waitFor();
  expect("the drawer's Design offering its Text alone for you", (await tools.getByRole('radiogroup').count()) === 1 && (await tools.getByRole('radiogroup', { name: 'Text' }).count()) === 1);
  await tools.locator('[data-appearance^="text="]').last().click();
  await page.keyboard.press('Escape');
  await page.waitForFunction((was) => parseFloat(getComputedStyle(document.querySelector('.drawer .doc-peek .ProseMirror p')).fontSize) > was, peeked);
  const after = { peeked: await sizeIn('.drawer .doc-peek .ProseMirror p'), beside: await sizeIn('.view:not([data-away]) .library-line'), root: await page.evaluate(() => document.documentElement.dataset.readText ?? null) };
  expect(`the drawer's page larger and the library as it was, got ${JSON.stringify({ peeked, beside, after })}`, after.peeked > peeked && after.beside === beside && after.root === null);
  await page.screenshot({ path: join(out, `drawerseam-3-larger-${scheme}.png`) });
  // Its gear opens it whole, in a tab of its own.
  await head.locator('.topic-drawer-open').click();
  await page.locator('.view:not([data-away]) .topic-page:not([data-peek]) .topic-path-title', { hasText: 'Price list' }).waitFor();
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log("drawerseam: a page's Details and a document peeked at each rise to the workbench's top on a ground of their own, the » first, the page's Source, Aa, link, pin and gear kept in its own row at its right edge and acting on it, the peeked page's own row in the drawer's head and its Design's text size its own, and no scroll bar in the seam at rest, at 1280");
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
