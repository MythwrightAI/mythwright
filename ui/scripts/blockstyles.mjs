// A page's blocks styled by tokens from the Design panel (card 1221, the
// page builder's P5; `docs/pages.md`, *Its style*): at 1280, a page drawn as
// a web page, its hero section chosen, The block chosen sets its spacing,
// align, text and scheme from the library's tokens, each drawn at once (64px
// above and below, centred, the display size, on the dark scheme), said
// saved, and written into the section's own text; a key the library has not
// (`background: color.nope` on the columns) is shown in its sentence beside
// it, and chosen anew from the library it is drawn. The columns say two to a
// row, so at the Preview's phone width they stand side by side; At Phone, 1,
// and they stand one over another there and side by side at a desktop's.
// Blocks puts the library's card after the chosen block. The same page on its
// site (the Design page's Site, Preview the page) is drawn with the same keys:
// 64px, centred, 24px words, a dark ground; side by side at 1280 and one over
// another at 390. At 390 the panel is a sheet at the screen's foot, a block
// above it pressed is chosen, and its align set there.
//
//   DAEMON=../target/debug/factory node scripts/blockstyles.mjs [out-dir]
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
const data = join(out, 'blockstyles-data');
const home = join(out, 'blockstyles-home');
const shot = (name) => join(out, `blockstyles-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const BODY = [
  '```section',
  'id: hero',
  'background: color.surface-raised',
  '# Handmade stoneware',
  'Thrown and glazed in our studio by the river.',
  '```',
  '',
  '````columns',
  'id: plans',
  'columns: 2',
  'background: color.nope',
  '### Made by hand',
  'Every piece is thrown on the wheel.',
  '---',
  '### Glazes we mix',
  'Lead-free and food safe.',
  '````',
  '',
  'Visit on Saturdays.',
  '',
].join('\n');

/** How light a colour of CSS is, from 0 to 1. */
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
  const bodyOf = async (topic) => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data.body;
  /** How a block (by its id) is drawn where `root` is: its room above, its words' alignment and size, its ground and its words' colour. */
  const drawnOf = (page, id, root) =>
    page.evaluate(
      ({ id, root }) => {
        const block = document.querySelector(`${root} [data-block="${id}"]`);
        if (!block) return null;
        const style = getComputedStyle(block);
        const words = block.querySelector('p, .prose-text');
        return { padding: style.paddingTop, align: style.textAlign, size: words ? getComputedStyle(words).fontSize : null, ground: style.backgroundColor, ink: style.color };
      },
      { id, root },
    );
  /** Whether the columns of `id` stand side by side, where `root` is. */
  const sideBySide = (page, id, root) =>
    page.evaluate(
      ({ id, root }) => {
        const columns = [...document.querySelectorAll(`${root} [data-block="${id}"] > .laid-column`)].map((one) => one.getBoundingClientRect());
        return columns.length === 2 && Math.abs(columns[0].top - columns[1].top) < 2 && columns[1].left > columns[0].left;
      },
      { id, root },
    );

  const title = 'Fern and Kiln';
  const topic = JSON.parse((await cli('page', 'make', title, '--body', BODY, '--project', 'shop', '--json')).stdout).id;
  await cli('page', 'web', topic, 'on');
  const siteFile = join(out, 'blockstyles-site.json');
  await writeFile(siteFile, `${JSON.stringify({ title: 'Fern and Kiln', pages: [{ route: '/about', page: topic }] }, null, 2)}\n`);
  await cli('file', 'write', 'shop', 'design/site.json', '--from', siteFile);
  const path = `/topic/${encodeURIComponent(title)}`;

  // ---- At 1280: the hero chosen, its keys set from the panel and drawn at once.
  const { context, page } = await signedIn(1280, 900, path);
  const top = page.locator('.view .topic-page:not([data-peek]) .page-top').first();
  await page.locator('.topic-article [data-block="hero"]').first().waitFor();
  const before = await drawnOf(page, 'hero', '.topic-article');
  await top.getByRole('button', { name: 'Design', exact: true }).click();
  const panel = page.getByRole('region', { name: 'Design', exact: true });
  await panel.waitFor();
  await page.locator('.topic-article [data-block="hero"] h1').first().click();
  const chosen = panel.locator('.design-part[data-part="The block chosen"]');
  await chosen.locator('.design-chosen[data-chosen-block="hero"]').waitFor();
  const offered = await chosen.locator('[data-key="text"] option').allTextContents();
  expect(`the library's text sizes offered by their names, got ${offered.join(', ')}`, ['Small', 'Body', 'Large', 'Display'].every((one) => offered.includes(one)));
  await chosen.locator('[data-key="spacing"] select').selectOption('space.8');
  await chosen.locator('[data-key="align"] select').selectOption('centre');
  await chosen.locator('[data-key="text"] select').selectOption('text.display');
  await chosen.locator('[data-key="scheme"] select').selectOption('scheme.dark');
  await panel.getByText('Saved, live for everyone').waitFor();
  await waitFor(page, 'the hero drawn with its keys', () => {
    const hero = document.querySelector('.topic-article [data-block="hero"]');
    const style = hero && getComputedStyle(hero);
    return style?.paddingTop === '64px' && style.textAlign === 'center' && getComputedStyle(hero.querySelector('p, .prose-text')).fontSize === '24px';
  });
  const app = await drawnOf(page, 'hero', '.topic-article');
  expect(`the hero on the dark scheme, its words light (before ${JSON.stringify(before)}, now ${JSON.stringify(app)})`, lightness(app.ground) < 0.2 && lightness(app.ink) > 0.8);
  await chosen.scrollIntoViewIfNeeded();
  await picture(page, 'hero-1280');
  await waitFor(page, 'the page saved', () => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', undefined, 20000);
  let body = '';
  for (let asked = 0; asked < 50 && !body.includes('scheme: scheme.dark'); asked += 1) {
    body = await bodyOf(topic);
    if (!body.includes('scheme: scheme.dark')) await page.waitForTimeout(200);
  }
  expect(`the keys written into the hero's own text, the rest as it was (${JSON.stringify(body)})`, body.startsWith('```section\nid: hero\nbackground: color.surface-raised\nspacing: space.8\nalign: centre\ntext: text.display\nscheme: scheme.dark\n# Handmade stoneware\n') && body.includes('Visit on Saturdays.'));

  // ---- The columns: a token the library has not, said in its sentence; chosen anew, drawn.
  await page.locator('.topic-article [data-block="plans"] h3').first().click();
  await chosen.locator('.design-chosen[data-chosen-block="plans"]').waitFor();
  const wrong = chosen.locator('[data-key="background"] .design-key-wrong');
  await wrong.waitFor();
  expect('the wrong token said in its sentence', (await wrong.innerText()).trim() === 'color.nope is no colour of the design library.');
  await chosen.scrollIntoViewIfNeeded();
  await picture(page, 'wrong-1280');
  await chosen.locator('[data-key="background"] select').selectOption('color.surface-raised');
  await wrong.waitFor({ state: 'detached' });
  await waitFor(page, 'the columns on the raised surface', () => getComputedStyle(document.querySelector('.topic-article [data-block="plans"]')).backgroundColor !== 'rgba(0, 0, 0, 0)');

  // ---- Two to a row at every width: side by side even at the Preview's phone width; At Phone 1, one over another there.
  const preview = panel.locator('.design-part[data-part="Preview"]');
  await preview.getByRole('radio', { name: 'Phone 390' }).click();
  await page.locator('.topic-page[data-preview="phone"]').first().waitFor();
  expect('two to a row at a phone’s width while nothing is said there', await sideBySide(page, 'plans', '.topic-article'));
  await chosen.getByRole('radio', { name: 'Phone', exact: true }).click();
  await chosen.locator('.design-keys[data-at="phone"]').waitFor();
  await chosen.locator('[data-key="at.phone.columns"] select').selectOption('1');
  await waitFor(page, 'the columns one over another at a phone’s width', () => {
    const columns = [...document.querySelectorAll('.topic-article [data-block="plans"] > .laid-column')].map((one) => one.getBoundingClientRect());
    return columns.length === 2 && columns[1].top > columns[0].bottom - 2;
  });
  await chosen.scrollIntoViewIfNeeded();
  await picture(page, 'phone-override-1280');
  await preview.getByRole('radio', { name: 'Desktop' }).click();
  await waitFor(page, 'no preview', () => document.querySelector('.topic-page[data-preview]') === null);
  expect('side by side again at a desktop’s width', await sideBySide(page, 'plans', '.topic-article'));

  // ---- Blocks: the library's card put after the chosen block.
  const blocks = panel.locator('.design-part[data-part="Blocks"]');
  await blocks.locator('[data-put="card"]').click();
  await page.locator('.topic-article .laid-component[data-component="card"]').first().waitFor();
  await waitFor(page, 'the page saved', () => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', undefined, 20000);
  for (let asked = 0; asked < 50 && !body.includes('```component\nname: card\n```'); asked += 1) {
    body = await bodyOf(topic);
    if (!body.includes('```component\nname: card\n```')) await page.waitForTimeout(200);
  }
  expect(`the card put after the columns, the override written (${JSON.stringify(body)})`, /at\.phone\.columns: 1\n[\s\S]*````\n\n```component\nname: card\n```\n[\s\S]*Visit on Saturdays\./.test(body));
  await blocks.scrollIntoViewIfNeeded();
  await picture(page, 'blocks-1280');

  // ---- The same page on its site: the Design page's Site, Preview the page.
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
  await live.locator('[data-block="hero"]').waitFor();
  const onSite = await drawnOf(live, 'hero', 'body');
  expect(`the hero drawn on the site as in the app (${JSON.stringify(onSite)})`, onSite.padding === '64px' && onSite.align === 'center' && onSite.size === '24px' && lightness(onSite.ground) < 0.2 && lightness(onSite.ink) > 0.8);
  expect('the columns side by side on the site at 1280', await sideBySide(live, 'plans', 'body'));
  await picture(live, 'site-1280', true);
  const narrow = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await narrow.goto(live.url());
  await narrow.locator('[data-block="plans"]').waitFor();
  expect('the columns one over another on the site at 390', !(await sideBySide(narrow, 'plans', 'body')));
  const narrowHero = await drawnOf(narrow, 'hero', 'body');
  expect(`the hero's keys on the site at 390 too (${JSON.stringify(narrowHero)})`, narrowHero.padding === '64px' && narrowHero.align === 'center');
  await picture(narrow, 'site-390', true);
  await narrow.close();
  await context.close();

  // ---- At 390: the panel a sheet at the foot, a block above it pressed and chosen, its align set there.
  const phone = await signedIn(390, 844, path);
  const phoneTop = phone.page.locator('.view .topic-page:not([data-peek]) .page-top').first();
  await phone.page.locator('.topic-article [data-block="hero"]').first().waitFor();
  await phoneTop.getByRole('button', { name: 'Design', exact: true }).click();
  const sheet = phone.page.getByRole('region', { name: 'Design', exact: true });
  await sheet.waitFor();
  await waitFor(phone.page, 'the panel a sheet at the foot of the screen, the page above it', () => {
    const box = document.querySelector('.design-pane')?.closest('.drawer')?.getBoundingClientRect();
    return box !== undefined && box.top > 300 && box.bottom >= innerHeight - 2 && box.left <= 1;
  });
  await settled(phone.page);
  await phone.page.locator('.topic-article [data-block="hero"] h1').first().click();
  const phoneChosen = sheet.locator('.design-part[data-part="The block chosen"]');
  await phoneChosen.locator('.design-chosen[data-chosen-block="hero"]').waitFor();
  await phoneChosen.scrollIntoViewIfNeeded();
  await phoneChosen.locator('[data-key="align"] select').selectOption('end');
  await waitFor(phone.page, 'the hero’s words at its end', () => getComputedStyle(document.querySelector('.topic-article [data-block="hero"]')).textAlign === 'end');
  await picture(phone.page, 'sheet-390');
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
console.log(`blockstyles: all good; pictures in ${out}`);
