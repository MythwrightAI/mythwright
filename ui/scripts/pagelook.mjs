// A page's own colour scheme, typeface and text size (card 1221, the page
// builder's This page; `docs/pages.md`, *Design*): at 1280, the Design panel's
// This page sets Scheme Dark, Typeface Serif and Text Large from the project's
// design library: the page drawn at once on the dark scheme in serif letters at
// 20px, "Saved, live for everyone", kept as the page's fields (`mw page show`),
// still so read again, and Details' Page group showing the same; its site (the
// Design page's Site, Preview the page) draws it so too, at 1280 and at 390.
// At 390, the panel a sheet at the foot: Scheme Dark from This page draws the
// page dark, and The site's draws it as it was again.
//
//   DAEMON=../target/debug/factory node scripts/pagelook.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const data = join(out, 'pagelook-data');
const home = join(out, 'pagelook-home');
const shot = (name) => join(out, `pagelook-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 26 });

/** How light a colour is, 0 to 1. */
const lightness = (rgb) => {
  const [r, g, b] = (rgb.match(/[\d.]+/g) ?? ['0', '0', '0']).map(Number);
  return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
};

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');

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
  const signedIn = async (width, height, path) => {
    const context = await browser.newContext({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500 });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${width}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}${path}`);
    lastPage = page;
    return { context, page };
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name, full = false) => {
    await settled(page);
    await page.screenshot({ path: shot(name), fullPage: full });
  };
  const waitFor = async (page, what, holds, arg, timeout = 10000) => {
    await page.waitForFunction(holds, arg, { timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const fieldsOf = async (topic) => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data;
  /** How the page is drawn in the factory: its ground, its words' colour, the post's letters and their size. */
  const inFactory = (page) =>
    page.evaluate(() => {
      const top = document.querySelector('.view .topic-page:not([data-peek])');
      const words = top?.querySelector('.topic-post .ProseMirror p');
      if (!top || !words) return null;
      return { ground: getComputedStyle(top).backgroundColor, ink: getComputedStyle(words).color, face: getComputedStyle(words).fontFamily, size: getComputedStyle(words).fontSize, look: top.dataset.look ?? null };
    });
  /** How the site draws the page's article: its ground, its words' colour, letters and size. */
  const onSite = (page) =>
    page.evaluate(() => {
      const article = document.querySelector('article.topic-article');
      const words = article?.querySelector('.topic-post > *');
      if (!article || !words) return null;
      return { ground: getComputedStyle(article).backgroundColor, ink: getComputedStyle(words).color, face: getComputedStyle(words).fontFamily, size: getComputedStyle(words).fontSize, look: article.dataset.look ?? null };
    });
  const dark = (drawn) => drawn !== null && lightness(drawn.ground) < 0.2 && lightness(drawn.ink) > 0.75;
  const serif = (drawn) => drawn !== null && /Iowan Old Style|Georgia/.test(drawn.face);

  const title = 'Fern and Kiln';
  const topic = JSON.parse((await cli('page', 'make', title, '--body', 'Notes from the studio.\n\nThrown and glazed by the river.\n', '--project', 'shop', '--json')).stdout).id;
  const siteFile = join(out, 'pagelook-site.json');
  await writeFile(siteFile, `${JSON.stringify({ title: 'Fern and Kiln', pages: [{ route: '/about', page: topic }] }, null, 2)}\n`);
  await cli('file', 'write', 'shop', 'design/site.json', '--from', siteFile);
  const path = `/topic/${encodeURIComponent(title)}`;

  // ---- At 1280: Scheme, Typeface and Text chosen from This page, drawn at once and kept with the page.
  const { context, page } = await signedIn(1280, 900, path);
  const top = page.locator('.view .topic-page:not([data-peek]) .page-top').first();
  await page.locator('.topic-post .ProseMirror p').first().waitFor();
  const before = await inFactory(page);
  expect(`the page in the client's own look before (${JSON.stringify(before)})`, before !== null && !dark(before) && !serif(before) && before.look === null);
  await top.getByRole('button', { name: 'Design', exact: true }).click();
  const panel = page.getByRole('region', { name: 'Design', exact: true });
  const own = panel.locator('.design-part[data-part="This page"]');
  await own.waitFor();
  const offered = await own.getByLabel('Scheme', { exact: true }).locator('option').allTextContents();
  expect(`the library's schemes offered by their names, got ${offered.join(', ')}`, ['Light', 'Dark', 'Accent'].every((one) => offered.includes(one)));
  await own.getByLabel('Scheme', { exact: true }).selectOption('scheme.dark');
  await own.getByLabel('Typeface', { exact: true }).selectOption('font.family.serif');
  await own.getByLabel('Text', { exact: true }).selectOption('text.large');
  await panel.getByText('Saved, live for everyone').waitFor();
  await waitFor(page, 'the page drawn on the dark scheme, in serif letters at 20px', () => {
    const top = document.querySelector('.view .topic-page:not([data-peek])');
    const words = top?.querySelector('.topic-post .ProseMirror p');
    return words && getComputedStyle(words).fontSize === '20px' && /Iowan Old Style|Georgia/.test(getComputedStyle(words).fontFamily) && top.dataset.look === 'scheme typeface text';
  });
  const after = await inFactory(page);
  expect(`the page on the dark scheme, its words light (${JSON.stringify(after)})`, dark(after));
  await picture(page, 'set-1280');
  let fields = {};
  for (let asked = 0; asked < 50 && fields.page_text !== 'text.large'; asked += 1) {
    fields = await fieldsOf(topic);
    if (fields.page_text !== 'text.large') await page.waitForTimeout(200);
  }
  expect(`the three kept as the page's fields (${JSON.stringify(fields)})`, fields.page_scheme === 'scheme.dark' && fields.page_typeface === 'font.family.serif' && fields.page_text === 'text.large');

  // ---- Read again: still so; and Details' Page group says the same.
  await page.reload();
  await page.locator('.topic-post .ProseMirror p').first().waitFor();
  await waitFor(page, 'the look worn again after reading the page again', () => document.querySelector('.view .topic-page:not([data-peek])')?.dataset.look === 'scheme typeface text');
  expect('the page still dark, serif and large', dark(await inFactory(page)) && serif(await inFactory(page)) && (await inFactory(page)).size === '20px');
  await page.locator('.view .topic-page:not([data-peek]) .page-top').first().locator('.topic-drawer-open').click();
  const group = page.locator('.topic-page-settings');
  await group.waitFor();
  expect('Details showing Scheme Dark', (await group.getByLabel('Scheme', { exact: true }).inputValue()) === 'scheme.dark');
  expect('Details showing Text Large', (await group.getByLabel('Text', { exact: true }).inputValue()) === 'text.large');

  // ---- The same page on its site: the Design page's Site, Preview the page, at 1280 and 390.
  const design = await context.newPage();
  design.on('pageerror', (err) => problems.push(`design: ${err.message}`));
  await design.goto(`${url}/shop/design`);
  await design.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
  const site = design.getByRole('region', { name: 'Site' });
  const opening = context.waitForEvent('page');
  await site.getByRole('button', { name: 'Preview the page /about', exact: true }).click();
  const live = await opening;
  live.on('pageerror', (err) => problems.push(`live: ${err.message}`));
  await live.waitForLoadState();
  await live.locator('article.topic-article').waitFor();
  const there = await onSite(live);
  expect(`the site drawing the page dark, serif, 20px (${JSON.stringify(there)})`, dark(there) && serif(there) && there.size === '20px' && there.look === 'scheme typeface text');
  await picture(live, 'site-1280', true);
  const narrow = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await narrow.goto(live.url());
  await narrow.locator('article.topic-article').waitFor();
  const narrowly = await onSite(narrow);
  expect(`the site drawing it so at 390 too (${JSON.stringify(narrowly)})`, dark(narrowly) && serif(narrowly) && narrowly.size === '20px');
  await picture(narrow, 'site-390', true);
  await narrow.close();
  await context.close();

  // ---- At 390: the panel a sheet; Scheme Dark draws the page dark, and The site's draws it as it was.
  await cli('record', 'set', topic, 'page_scheme=', 'page_typeface=', 'page_text=');
  const phone = await signedIn(390, 844, path);
  await phone.page.locator('.topic-post .ProseMirror p').first().waitFor();
  await waitFor(phone.page, 'the page in its own look again', () => document.querySelector('.view .topic-page:not([data-peek])')?.dataset.look === undefined);
  await phone.page.locator('.view .topic-page:not([data-peek]) .page-top').first().getByRole('button', { name: 'Design', exact: true }).click();
  const sheet = phone.page.getByRole('region', { name: 'Design', exact: true }).locator('.design-part[data-part="This page"]');
  await sheet.waitFor();
  await sheet.getByLabel('Scheme', { exact: true }).selectOption('scheme.dark');
  await waitFor(phone.page, 'the page dark at 390', () => document.querySelector('.view .topic-page:not([data-peek])')?.dataset.look === 'scheme');
  expect('the page on the dark scheme at 390', dark(await inFactory(phone.page)));
  await picture(phone.page, 'set-390');
  await sheet.getByLabel('Scheme', { exact: true }).selectOption('');
  await waitFor(phone.page, "the page as it was once The site's is chosen", () => document.querySelector('.view .topic-page:not([data-peek])')?.dataset.look === undefined);
  expect('the page light again at 390', !dark(await inFactory(phone.page)));
  for (let asked = 0; asked < 50 && fields.page_scheme; asked += 1) {
    fields = await fieldsOf(topic);
    if (fields.page_scheme) await phone.page.waitForTimeout(200);
  }
  expect(`the scheme said no more (${JSON.stringify(fields.page_scheme)})`, !fields.page_scheme);
  await phone.context.close();

  expect(`no errors on the page (${problems.join('; ')})`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  await lastPage?.screenshot({ path: shot('failed') }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pagelook: all good; pictures in ${out}`);
