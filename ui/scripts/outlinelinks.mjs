// A channel and a page shown under a project by a link in its outline, not
// as the project's own (`src/outlinelinks.ts`, `views/outlinelinks.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/outlinelinks.mjs [out-dir]
//
// Shop has a board and a folder, Elsewhere. #design is an open channel of
// no project, Pricing a private one of Ada's, and Style guide and Glossary
// pages of the factory's wikis. Ada links #design from Shop's New… (Link a
// channel…, a picker found by typing, chosen by Enter) and Style guide from
// Elsewhere's (Link a page…, chosen by pointer): each is drawn where it was
// linked with its own mark (`#`, the page's icon) and a small link mark at
// the end of its name, inside its line, and opens the channel or the page
// where it is. Pricing is shown under Shop from its own menu in Channels
// (Show in a project…), drawn with its lock, and Glossary from its menu in
// Pages. Nell, a member who is not in Pricing, is drawn the rest and never
// Pricing, whose name is nowhere in her panel. #design is moved into
// Elsewhere by Move to…, Shop's page lists what is linked under it, marked
// as links, and Remove link takes #design out with the channel where it
// was. Pricing deleted for good is drawn nowhere, and Shop's page lists its
// link as A channel deleted for good, never by its name, with Remove link,
// which takes it out of the outline (card 818). Lore links from the command
// line Errata, a page with nothing under it, and Handbook, a wiki of three
// pages, placing nothing by hand: Handbook comes after Lore's board with a
// + that unfolds it into its pages, each opening, its fold kept across a
// reading of the page; Errata, and Glossary under Notes, come last (card
// 1035), at 1280 and at 390. Nothing of the panel, the
// page's links or the picker lies over anything else or
// scrolls sideways. The environment variables are those of walkthrough.mjs;
// SCHEME=light for the light pictures.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'outlinelinks-data');
const home = join(out, 'outlinelinks-home');
const hers = join(out, 'outlinelinks-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
// The daemon and the command line are given homes of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env: as(home),
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('project', 'outline', 'shop', '--folder', 'Elsewhere');
  await cli('channel', 'create', 'design');
  await cli('channel', 'create', 'Pricing', '--kept');
  await cli('page', 'make', 'Style', 'guide');
  await cli('page', 'make', 'Glossary');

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
  const panel = (page, name) => page.getByRole('navigation', { name, exact: true });
  const railTo = async (page, name) => {
    const button = page.locator('.rail').getByRole('button', { name, exact: true });
    if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
    await panel(page, name).waitFor();
  };
  const shop = (page) => resourcesOf(page).locator('[data-project="shop"]');
  // Somebody's page, signed in, with Resources showing and everything of it unfolded.
  const signedIn = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await unfoldAll(page);
    await railTo(page, 'Resources');
    await shop(page).locator(':scope > .tree').waitFor();
    return page;
  };
  /** What is drawn under a project (Shop where none is said), line by line, each said with the folders it is in and `~` after a link's name; read in the page. */
  const LINES = (id = 'shop') => {
    const project = document.querySelector(`nav[aria-label="Resources"] [data-project="${id}"] > .tree`);
    if (!project) return [];
    const said = [];
    const walk = (box, within) => {
      for (const one of box.children) {
        if (one.matches('[data-outline]')) {
          const name = one.querySelector('.nav-item .truncate').textContent.trim();
          said.push(`${[...within, name].join('/')}/`);
          const under = one.querySelector(':scope > div > .tree');
          if (under) walk(under, [...within, name]);
          continue;
        }
        const item = one.matches('.nav-item') ? one : one.querySelector(':scope > .nav-row .nav-item, :scope > .nav-item, :scope > .nav-line > .nav-item');
        if (item) said.push([...within, item.querySelector('.truncate').textContent.trim()].join('/') + (item.querySelector('.link-mark') ? '~' : ''));
      }
    };
    walk(project, []);
    return said;
  };
  const drawn = async (page, meant, what, id = 'shop') => {
    const wanted = JSON.stringify(meant);
    const reached = await page
      .waitForFunction(`JSON.stringify((${LINES.toString()})(${JSON.stringify(id)})) === ${JSON.stringify(wanted)}`, undefined, { timeout: 15_000 })
      .then(() => true, () => false);
    if (!reached) expect(`${what}: ${wanted}, got ${JSON.stringify(await page.evaluate(LINES, id))}`, false);
  };
  const crowded = async (page, what, within = ['nav[aria-label="Resources"]']) => {
    const wrong = (await Promise.all(within.map((one) => pageCrowded(page, one)))).flat();
    expect(`${what}: nothing over anything else or past its sides, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`${what}: nothing to scroll sideways, got ${sideways}px`, sideways <= 0);
  };
  const rowMenu = (page) => page.locator('.row-menu:not(.row-beside)');
  const beside = (page) => page.locator('.row-menu.row-beside');
  const line = (page, words) => rowMenu(page).getByRole('menuitem', { name: words, exact: true });
  /** Opens the menu at the end of a line, by the button called `label`, in `within`. */
  const menuOf = async (within, page, label) => {
    const more = within.getByRole('button', { name: label, exact: true });
    await more.waitFor();
    await more.click();
    await rowMenu(page).waitFor();
  };
  /** Presses `first` in the open menu, and then `then` in the menu beside it. */
  const besideTo = async (page, first, then, which = 'first') => {
    await line(page, first)[which]().click();
    await beside(page).waitFor();
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
    const offered = (await beside(page).locator(':scope > button .truncate').allTextContents()).map((one) => one.trim());
    await beside(page).getByRole('menuitemradio', { name: then, exact: true }).or(beside(page).getByRole('menuitem', { name: then, exact: true })).first().click();
    await rowMenu(page).waitFor({ state: 'detached' });
    return offered;
  };
  /** A link's line under Shop, by what its name says. */
  const linkLine = (page, words) => shop(page).locator('[data-link] .nav-item', { hasText: words }).first();
  /** That a link's mark stands inside its line, after its name, and its name is not cut short by it. */
  const markedInLine = async (page, words, what) => {
    const boxes = await linkLine(page, words).evaluate((item) => {
      const box = (one) => one.getBoundingClientRect();
      const [line, name, mark] = [box(item), box(item.querySelector('.truncate')), box(item.querySelector('.link-mark'))];
      return { line: [line.left, line.right, line.top, line.bottom], name: [name.left, name.right, name.top, name.bottom], mark: [mark.left, mark.right, mark.top, mark.bottom], cut: item.querySelector('.truncate').scrollWidth > item.querySelector('.truncate').clientWidth };
    });
    const [ll, lr, lt, lb] = boxes.line;
    const [, nr] = boxes.name;
    const [ml, mr, mt, mb] = boxes.mark;
    expect(`${what}: the link mark after the name and inside the line, got ${JSON.stringify(boxes)}`, ml >= nr - 0.5 && mr <= lr + 0.5 && ml >= ll && mt >= lt - 0.5 && mb <= lb + 0.5 && mr - ml > 4 && !boxes.cut);
  };

  // ── A channel linked from Shop's New…, found by typing and chosen by Enter ─
  const page = await signedIn('ada@example.com');
  await drawn(page, ['Elsewhere/', 'Board'], 'Shop before anything is linked');
  await menuOf(resourcesOf(page), page, 'More for Shop');
  await line(page, 'New…').click();
  await beside(page).waitFor();
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.row-beside')).visibility !== 'hidden');
  const news = (await beside(page).locator(':scope > button .truncate').allTextContents()).map((one) => one.trim());
  expect(`New… to offer Link a channel… and Link a page…, got ${news.join(', ')}`, news.includes('Link a channel…') && news.includes('Link a page…'));
  await beside(page).getByRole('menuitem', { name: 'Link a channel…', exact: true }).click();
  const picker = page.locator('.modal.link-picker');
  await picker.waitFor();
  const offers = async () => (await picker.locator('.link-offer .truncate').allTextContents()).map((one) => one.trim());
  await page.waitForFunction(() => document.querySelectorAll('.link-picker .link-offer').length > 0);
  const all = await offers();
  expect(`the picker to offer the channels Ada reads, Pricing among them, got ${all.join(', ')}`, all.includes('design') && all.includes('Pricing'));
  await picker.locator('.link-find').fill('des');
  await page.waitForFunction(() => [...document.querySelectorAll('.link-picker .link-offer .truncate')].map((one) => one.textContent.trim()).join() === 'design');
  await crowded(page, 'the picker', ['.modal']);
  await page.screenshot({ path: `${out}/outlinelinks-1-picker-${scheme}.png` });
  await picker.locator('.link-find').press('Enter');
  await picker.waitFor({ state: 'detached' });
  await drawn(page, ['Elsewhere/', 'Board', 'design~'], '#design linked at the end of Shop');
  await markedInLine(page, 'design', '#design under Shop');
  const glyph = await linkLine(page, 'design').locator('.glyph').textContent();
  expect(`#design drawn with its #, got ${glyph}`, glyph.trim() === '#');

  // ── A page linked from a folder's New…, chosen by pointer ───────────────
  await menuOf(resourcesOf(page), page, 'Elsewhere: more');
  await besideTo(page, 'New…', 'Link a page…');
  await picker.waitFor();
  await picker.locator('.link-find').fill('style');
  await picker.locator('.link-offer', { hasText: 'Style guide' }).click();
  await picker.waitFor({ state: 'detached' });
  await drawn(page, ['Elsewhere/', 'Elsewhere/Style guide~', 'Board', 'design~'], 'Style guide linked in Elsewhere, unfolded where it landed');
  await markedInLine(page, 'Style guide', 'Style guide under Elsewhere');

  // ── Each opens where it is ───────────────────────────────────────────────
  await linkLine(page, 'design').click();
  await page.locator('.view-head h1', { hasText: '# design' }).waitFor();
  await linkLine(page, 'Style guide').click();
  await page.locator('.topic-page-title').first().waitFor();
  const title = await page.locator('.topic-page-title').first().evaluate((one) => one.value ?? one.innerText);
  expect(`the page linked to open as itself, got ${title}`, title.trim() === 'Style guide');

  // ── Pricing shown under Shop from its own menu in Channels, Glossary from its menu in Pages ─
  await railTo(page, 'Channels');
  await menuOf(panel(page, 'Channels'), page, 'More for Pricing');
  const projectsOffered = await besideTo(page, 'Show in a project…', 'Shop');
  expect(`Show in a project… to offer Shop, got ${projectsOffered.join(', ')}`, projectsOffered.includes('Shop'));
  await railTo(page, 'Pages');
  await menuOf(panel(page, 'Pages'), page, 'Glossary: more');
  await besideTo(page, 'Show in a project…', 'Shop');
  await railTo(page, 'Resources');
  await drawn(page, ['Elsewhere/', 'Elsewhere/Style guide~', 'Board', 'design~', 'Pricing~', 'Glossary~'], 'Pricing and Glossary at the end of Shop');
  const lock = await linkLine(page, 'Pricing').locator('.glyph .kept-lock').count();
  expect('Pricing drawn with its lock', lock === 1);
  // Still in Channels where it was, and no project's.
  await railTo(page, 'Channels');
  await panel(page, 'Channels').getByRole('button', { name: 'More for #design', exact: true }).waitFor();
  await railTo(page, 'Resources');
  await crowded(page, 'the side panel with links');
  await page.mouse.move(700, 500);
  await page.screenshot({ path: `${out}/outlinelinks-2-linked-${scheme}.png` });

  // ── Nell, who is not in Pricing, is drawn the rest and never Pricing ─────
  const theirs = await signedIn('nell@example.com');
  await drawn(theirs, ['Elsewhere/', 'Elsewhere/Style guide~', 'Board', 'design~', 'Glossary~'], "Shop on Nell's page, without Pricing");
  const named = await resourcesOf(theirs).evaluate((nav) => nav.textContent.includes('Pricing'));
  expect("Pricing's name nowhere in Nell's panel", !named);
  await theirs.mouse.move(700, 500);
  await theirs.screenshot({ path: `${out}/outlinelinks-3-member-${scheme}.png` });

  // ── Moved into Elsewhere by Move to…, listed on Shop's page ──────────────
  await menuOf(resourcesOf(page), page, '#design: more');
  const ofLink = (await rowMenu(page).locator(':scope > button .truncate').allTextContents()).map((one) => one.trim());
  // The channel's own lines come first, as in the Channels panel (card 1477, `channelmenu.mjs`), and then the link's: the
  // last Move to… and what follows it.
  const own = ofLink.slice(ofLink.lastIndexOf('Move to…'));
  expect(`a link's menu to end with the link's own Move to… and Remove link, and no Rename… of it, got ${ofLink.join(', ')}`, own.includes('Move to…') && own.includes('Remove link') && !own.includes('Rename…'));
  expect(`the channel's lines before them, got ${ofLink.join(', ')}`, ofLink.indexOf('Move to…') < ofLink.lastIndexOf('Move to…'));
  await besideTo(page, 'Move to…', 'Elsewhere', 'last');
  await drawn(page, ['Elsewhere/', 'Elsewhere/Style guide~', 'Elsewhere/design~', 'Board', 'Pricing~', 'Glossary~'], '#design moved into Elsewhere');
  await drawn(theirs, ['Elsewhere/', 'Elsewhere/Style guide~', 'Elsewhere/design~', 'Board', 'Glossary~'], "#design moved on Nell's page too");
  await shop(page).locator(':scope > .nav-row .nav-item, :scope > .nav-line > .nav-item').first().click();
  const here = page.locator('.linked-here');
  await here.waitFor();
  const listed = (await here.locator('.linked-line .truncate').allTextContents()).map((one) => one.trim());
  expect(`Shop's page to list what is linked under it, got ${listed.join(', ')}`, JSON.stringify(listed) === JSON.stringify(['Style guide', 'design', 'Pricing', 'Glossary']));
  expect("each marked as a link on Shop's page", (await here.locator('.linked-line .link-mark').count()) === 4);
  await page.screenshot({ path: `${out}/outlinelinks-4-page-${scheme}.png` });

  // ── Removed: the link goes, the channel stays ───────────────────────────
  await menuOf(resourcesOf(page), page, '#design: more');
  await line(page, 'Remove link').click();
  await drawn(page, ['Elsewhere/', 'Elsewhere/Style guide~', 'Board', 'Pricing~', 'Glossary~'], '#design no longer under Shop');
  await drawn(theirs, ['Elsewhere/', 'Elsewhere/Style guide~', 'Board', 'Glossary~'], "#design gone from Shop on Nell's page");
  await railTo(page, 'Channels');
  await panel(page, 'Channels').getByRole('button', { name: 'More for #design', exact: true }).waitFor();
  const outline = (await cli('project', 'outline', 'shop')).stdout;
  expect(`the terminal to say the links by name, got ${outline}`, outline.includes('(a link to Style guide)') && outline.includes('(a link to Pricing)') && !outline.includes('#design'));

  // ── Pricing deleted for good: drawn nowhere, and listed on Shop's page as gone, with Remove link ──
  await railTo(page, 'Resources');
  await shop(page).locator(':scope > .nav-row .nav-item, :scope > .nav-line > .nav-item').first().click();
  await here.locator('.linked-line', { hasText: 'Pricing' }).waitFor();
  await cli('trash', '--keep', '0');
  await cli('channel', 'remove', 'Pricing', '--force');
  await drawn(page, ['Elsewhere/', 'Elsewhere/Style guide~', 'Board', 'Glossary~'], 'Pricing, deleted for good, drawn nowhere under Shop');
  const goneLine = here.locator('.linked-gone');
  await goneLine.waitFor();
  const goneSaid = (await goneLine.locator('.truncate').textContent()).trim();
  expect(`the link to what was deleted for good said as what it was, and never by its name, got "${goneSaid}"`, goneSaid === 'A channel deleted for good' && !(await here.textContent()).includes('Pricing'));
  const stillListed = (await here.locator('.linked-line:not(.linked-gone) .truncate').allTextContents()).map((one) => one.trim());
  expect(`the other links listed as before, got ${stillListed.join(', ')}`, JSON.stringify(stillListed) === JSON.stringify(['Style guide', 'Glossary']));
  await crowded(page, "Shop's page with a link to what is gone", ['.linked-here']);
  await page.screenshot({ path: `${out}/outlinelinks-5-gone-${scheme}.png` });
  const told = (await cli('project', 'outline', 'shop')).stdout;
  expect(`the terminal to tell the link to what was deleted for good by its key, got ${told}`, told.includes('It links to what was deleted for good: `link:channel:') && !told.includes('Pricing'));
  await goneLine.getByRole('button', { name: 'Remove link', exact: true }).click();
  await goneLine.waitFor({ state: 'detached' });
  const after = (await cli('project', 'outline', 'shop', '--json')).stdout;
  expect(`the link gone from the outline, got ${after}`, !after.includes('link:channel:'));

  // ── A wiki linked from the command line unfolds into its pages, and a leaf comes after every line that unfolds (card 1035) ─
  // Lore links Errata, a page with nothing under it, and then Handbook, a wiki of three pages; Notes links Glossary
  // alone. Neither places anything by hand.
  const pageMade = async (...words) => JSON.parse((await cli('page', 'make', ...words, '--json')).stdout);
  const handbook = await pageMade('Handbook');
  const handbookId = handbook.id ?? handbook.page?.id;
  expect(`Handbook made with an id, got ${JSON.stringify(handbook)}`, typeof handbookId === 'string');
  for (const one of ['Rules', 'Lanes', 'Roles']) await pageMade(one, '--under', handbookId);
  await pageMade('Errata');
  for (const [id, name, links] of [
    ['lore', 'Lore', ['page:Errata', 'page:Handbook']],
    ['notes', 'Notes', ['page:Glossary']],
  ]) {
    await cli('project', 'create', '--bare', name);
    await cli('apply', 'std/board', '--project', id);
    for (const link of links) await cli('project', 'outline', id, '--link-to', link);
  }
  await railTo(page, 'Resources');
  const lore = resourcesOf(page).locator('[data-project="lore"]');
  await unfold(page, lore.locator(':scope > .nav-row > .nav-twist'));
  await unfold(page, resourcesOf(page).locator('[data-project="notes"] > .nav-row > .nav-twist'));
  await lore.locator('[data-link]').nth(1).waitFor();
  await page.mouse.move(700, 500);
  await page.screenshot({ path: `${out}/outlinelinks-6-wiki-folded-${scheme}.png` });
  await drawn(page, ['Board', 'Handbook~', 'Errata~'], 'Lore: the wiki after its board, and the page with nothing under it last', 'lore');
  await drawn(page, ['Board', 'Glossary~'], 'Notes: the page with nothing under it after its board', 'notes');
  const wikiLine = lore.locator(`[data-link="link:page:${handbookId}"]`);
  const toggle = wikiLine.locator(':scope > .nav-row > button.nav-twist');
  expect('Handbook to have a + that unfolds it', (await toggle.count()) === 1 && (await toggle.getAttribute('aria-label')) === 'Unfold Handbook');
  expect('Errata, which holds no page, to have none', (await lore.locator('[data-link] .nav-row', { hasText: 'Errata' }).locator('button.nav-twist').count()) === 0);
  await unfold(page, toggle);
  const under = wikiLine.locator('.linked-pages .wiki-page');
  await under.nth(2).waitFor();
  const titles = (await under.locator('.nav-item .truncate').allTextContents()).map((one) => one.trim());
  expect(`Handbook to unfold into its three pages, got ${titles.join(', ')}`, JSON.stringify(titles) === JSON.stringify(['Rules', 'Lanes', 'Roles']));
  for (const one of titles) {
    await under.locator('.nav-item', { hasText: one }).first().click();
    await page.waitForFunction((meant) => [...document.querySelectorAll('.topic-page-title')].some((title) => (title.value ?? title.innerText).trim() === meant), one);
  }
  await crowded(page, 'the side panel with a wiki unfolded under Lore');
  await page.mouse.move(700, 500);
  await page.screenshot({ path: `${out}/outlinelinks-7-wiki-1280-${scheme}.png` });
  // Its fold is remembered as any line's is: the page read again keeps it open.
  await page.reload();
  await railTo(page, 'Resources');
  await resourcesOf(page).locator(`[data-link="link:page:${handbookId}"] .linked-pages .wiki-page`).nth(2).waitFor();

  // ── At a phone's width ─
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  small.setDefaultTimeout(20_000);
  small.on('pageerror', (err) => problems.push(`390: ${err.message}`));
  await small.goto(url);
  await small.getByLabel('Email').fill('ada@example.com');
  await small.getByLabel('Password').fill('correct horse');
  await small.getByRole('button', { name: 'Sign in', exact: true }).last().tap();
  await small.locator('.panes').waitFor();
  if (!(await small.locator('.rail').isVisible())) await small.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await railTo(small, 'Resources');
  await unfold(small, resourcesOf(small).locator('[data-project="lore"] > .nav-row > .nav-twist'));
  await resourcesOf(small).locator('[data-project="lore"] [data-link]').nth(1).waitFor();
  await small.screenshot({ path: `${out}/outlinelinks-8-wiki-390-folded-${scheme}.png` });
  await drawn(small, ['Board', 'Handbook~', 'Errata~'], 'Lore at 390', 'lore');
  await unfold(small, resourcesOf(small).locator(`[data-link="link:page:${handbookId}"] > .nav-row > button.nav-twist`));
  await resourcesOf(small).locator(`[data-link="link:page:${handbookId}"] .linked-pages .wiki-page`).nth(2).waitFor();
  await small.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running' || one.effect?.getComputedTiming().iterations === Infinity));
  await crowded(small, 'the side panel at 390', ['.sidebar']);
  await small.screenshot({ path: `${out}/outlinelinks-8-wiki-390-${scheme}.png` });
  await phone.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
