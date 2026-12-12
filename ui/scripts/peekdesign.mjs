// The Design button in the head of a page peeked at in the drawer (card 1218,
// the drawer's own head row; spec 1246, "the same Design button sits in the
// drawer's head row"): at 1280, a library's document peeked at beside
// its library has Design where its Aa stood, and no Aa; pressed, a floating tool
// panel: For you, the size of its text in the drawer alone (larger there, the
// library as it was), and This page, its own rows, whose Scheme Dark draws the
// peeked page dark at once, "Saved, live for everyone", and still so peeked at
// again; Escape puts the panel away; Design it whole opens the document in a tab
// with its whole Design panel beside it. At 390, where nothing is peeked at
// beside (the document opens whole), its Design is its whole panel, a sheet, whose
// Scheme Dark draws it dark.
//
//   DAEMON=../target/debug/factory node scripts/peekdesign.mjs [out-dir]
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
const data = join(out, 'peekdesign-data');
const home = join(out, 'peekdesign-home');
const shot = (name) => join(out, `peekdesign-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** How light a colour is, 0 to 1. */
const lightness = (rgb) => {
  const [r, g, b] = (rgb.match(/[\d.]+/g) ?? ['0', '0', '0']).map(Number);
  return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
};

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Days');
  await cli('design', 'init', 'days');
  const docs = join(data, 'projects', 'days', 'docs');
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'hours.md'), '# Opening hours\n\nNine to five, most days.\n');
  await writeFile(join(docs, 'prices.md'), '# Price list\n\nMugs are ten each.\n');
  await cli('apply', 'std/docs', '--project', 'days');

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
  const waitFor = async (page, what, holds, arg, timeout = 10000) => {
    await page.waitForFunction(holds, arg, { timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name) => {
    await settled(page);
    await page.screenshot({ path: shot(name) });
  };

  for (const [width, height, title, words] of [
    [1280, 860, 'Price list', 'Mugs are ten each.'],
    [390, 844, 'Opening hours', 'Nine to five, most days.'],
  ]) {
    const touch = width < 500;
    const context = await browser.newContext({ viewport: { width, height }, isMobile: touch, hasTouch: touch });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(`${width}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/days/docs`);
    if (touch) {
      // ---- A phone peeks at nothing beside: the document opens whole, and its Design is its own whole panel, as a sheet.
      await page.locator('.library-line', { hasText: title }).locator('.rows-line').click();
      const whole = page.locator('.view:not([data-away]) .topic-page:not([data-peek])');
      await whole.locator('.ProseMirror p', { hasText: words }).waitFor();
      expect('no drawer peeking on a phone', (await page.locator('.drawer .doc-peek').count()) === 0);
      await whole.locator('.page-top').first().getByRole('button', { name: 'Design', exact: true }).click();
      const sheet = page.getByRole('region', { name: 'Design', exact: true });
      await sheet.locator('.design-part[data-part="This page"]').getByLabel('Scheme', { exact: true }).selectOption('scheme.dark');
      await sheet.getByText('Saved, live for everyone').waitFor();
      await waitFor(page, 'the document on the dark scheme at 390', () => document.querySelector('.view:not([data-away]) .topic-page:not([data-peek])')?.dataset.look === 'scheme');
      await picture(page, `sheet-${width}`);
      await context.close();
      continue;
    }
    const peek = async () => {
      await page.locator('.library-line', { hasText: title }).locator('.rows-line').click();
      await page.locator('.drawer .doc-peek .ProseMirror p', { hasText: words }).waitFor();
    };
    await peek();
    const head = page.locator('.drawer .drawer-head');
    const buttons = await head.locator('button').evaluateAll((all) => all.filter((one) => one.getClientRects().length > 0).map((one) => one.getAttribute('aria-label') || one.textContent.trim()));
    expect(`Design in the drawer's head and no Aa at ${width}, got ${JSON.stringify(buttons)}`, buttons.includes('Design') && !buttons.includes('Appearance'));

    // ---- Pressed: a tool panel of For you (the text here alone) and This page.
    await head.getByRole('button', { name: 'Design', exact: true }).click();
    const panel = page.getByRole('dialog', { name: 'Design' });
    await panel.waitFor();
    const box = await panel.boundingBox();
    expect(`the panel inside the window at ${width}, got ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= width + 0.5);
    const forYou = panel.locator('.design-part[data-part="For you"]');
    expect(`For you offering the text alone at ${width}`, (await forYou.getByRole('radiogroup').count()) === 1 && (await forYou.getByRole('radiogroup', { name: 'Text' }).count()) === 1);
    const size = (where) => page.evaluate((where) => parseFloat(getComputedStyle(document.querySelector(where)).fontSize), where);
    const before = await size('.drawer .doc-peek .ProseMirror p');
    await forYou.locator('[data-appearance^="text="]').last().click();
    await waitFor(page, `the drawer's text larger at ${width}`, (was) => parseFloat(getComputedStyle(document.querySelector('.drawer .doc-peek .ProseMirror p')).fontSize) > was, before);
    expect('nothing chosen for the whole client', await page.evaluate(() => document.documentElement.dataset.readText === undefined));

    // ---- This page: Scheme Dark draws the peeked page dark at once, for everyone.
    const own = panel.locator('.design-part[data-part="This page"]');
    await own.getByLabel('Scheme', { exact: true }).selectOption('scheme.dark');
    await panel.getByText('Saved, live for everyone').waitFor();
    await waitFor(page, `the peeked page on the dark scheme at ${width}`, () => document.querySelector('.drawer .topic-page[data-peek]')?.dataset.look === 'scheme');
    const ground = await page.evaluate(() => getComputedStyle(document.querySelector('.drawer .topic-page[data-peek]')).backgroundColor);
    expect(`the peeked page's ground dark at ${width}, got ${ground}`, lightness(ground) < 0.2);
    await picture(page, `panel-${width}`);
    await forYou.locator('[data-appearance="text=usual"]').click();

    // ---- Escape puts the panel away; peeked at again, the page is still dark.
    await page.keyboard.press('Escape');
    await panel.waitFor({ state: 'detached' });
    if (!touch) {
      await page.locator('.library-line', { hasText: title === 'Price list' ? 'Opening hours' : 'Price list' }).locator('.rows-line').click();
      await page.locator('.drawer .doc-peek').first().waitFor();
      await peek();
      await waitFor(page, 'the page still dark peeked at again', () => document.querySelector('.drawer .topic-page[data-peek]')?.dataset.look === 'scheme');
    }

    // ---- Design it whole: the document in a tab with its whole Design panel.
    await head.getByRole('button', { name: 'Design', exact: true }).click();
    await panel.getByRole('button', { name: 'Design it whole', exact: true }).click();
    await page.locator('.view:not([data-away]) .topic-page:not([data-peek])[data-designing]').waitFor();
    const whole = page.getByRole('region', { name: 'Design', exact: true });
    await whole.locator('.design-part[data-part="Blocks"]').waitFor();
    expect(`the whole panel's parts at ${width}`, (await whole.locator('.design-part').count()) >= 5);
    await picture(page, `whole-${width}`);
    await context.close();
  }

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
console.log(`peekdesign: all good; pictures in ${out}`);
