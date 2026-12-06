// A topic's page settings and its layout blocks (card 714), by the boxes
// and by the files. On a page of a project with the library that ships,
// each layout block its `/` menu offers (from `design/blocks.json`: two
// and three columns, a section, cards, a button, a gallery, a component
// and a form) is put in by typing `/` and a word of it, and is drawn in the
// editor as the page reads it: the columns side by side, the section on its
// colour, the button, the component and the form in their frames; the page
// keeps each as a block of Markdown. The drawer's Page tab chooses the
// template that ships, the library's widest width, the title over the
// cover and the header's colour, each kept with the topic. The site that
// shows the page (a route that names no template) is then opened by the
// Design page's Preview and published, and its page opened from the folder:
// drawn in the template the page chose, the cover across it with the title
// over it, the header in its colour, every block drawn, the component by
// the site's renderer and the form a form; at a phone's width the columns
// one over another and nothing wider than the phone. In the other scheme
// too.
//
//   DAEMON=../target/debug/factory node scripts/pagelayout.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdir, readdir, readFile, rm, stat, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { extname, join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pagelayout-data');
const home = join(out, 'pagelayout-home');
const scheme = process.env.SCHEME ?? 'dark';
const other = scheme === 'dark' ? 'light' : 'dark';
const shot = (name) => join(out, `pagelayout-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const write = async (path, text) => {
  const file = join(out, `pagelayout-${path.replaceAll('/', '-')}`);
  await writeFile(file, text);
  await cli('file', 'write', 'ponds', path, '--from', file);
};
/** The file ending so under `dir`, wherever it is below. */
async function under(dir, ending) {
  for (const entry of await readdir(dir, { withFileTypes: true }).catch(() => [])) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      const found = await under(path, ending);
      if (found) return found;
    } else if (path.endsWith(ending)) return path;
  }
  return null;
}
/** What a host says each kind of file is. */
const KINDS = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.png': 'image/png', '.svg': 'image/svg+xml', '.xml': 'application/xml', '.txt': 'text/plain' };
// A pond, drawn as SVG: a picture a browser draws without fetching anything.
const POND = `<svg xmlns="http://www.w3.org/2000/svg" width="320" height="240" viewBox="0 0 320 240"><rect width="320" height="240" fill="#bae6fd"/><ellipse cx="160" cy="150" rx="120" ry="50" fill="#0284c7"/><circle cx="250" cy="60" r="26" fill="#fde68a"/></svg>`;

/** The `/` menu's blocks put in, each by what is typed after `/`, and how each is found drawn in the editor and on the site. */
const BLOCKS = [
  { typed: 'two', title: 'Two columns', drawn: '.laid-columns[data-count="2"]' },
  { typed: 'three', title: 'Three columns', drawn: '.laid-columns[data-count="3"]' },
  { typed: 'section', title: 'Section', drawn: '.laid-section[data-background="color.surface-raised"]' },
  { typed: 'cards', title: 'Cards', drawn: '.laid-cards .laid-card' },
  { typed: 'button', title: 'Button', drawn: '.laid-button .laid-button-link' },
  { typed: 'gallery', title: 'Gallery', drawn: '.laid-gallery' },
  { typed: 'component', title: 'Component', drawn: '.laid-component' },
  { typed: 'site form', title: 'Site form', drawn: '.laid-form' },
];

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Ponds');
  await cli('design', 'init', 'ponds');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'About ponds', '--body', 'Ponds hold still water.', '--project', 'ponds', '--json')).stdout).id;
  const pictureFile = join(out, 'pagelayout-pond.svg');
  await writeFile(pictureFile, POND);
  const picture = /ratt_\w+/.exec((await cli('record', 'attach', topic, pictureFile)).stdout)?.[0];
  if (!picture) throw new Error('expected the picture attached, with its id said');
  await cli('page', 'cover', topic, 'sea');
  await write('design/site.json', `${JSON.stringify({ title: 'Ponds', lang: 'en', pages: [{ route: '/about', topic }], nav: [{ label: 'About', to: '/about' }] }, null, 2)}\n`);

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
  async function signedIn(path, options = {}) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme, ...options });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}${path}`);
    return page;
  }
  /** The topic as the daemon keeps it now, read as the page reads it. */
  const kept = (page) => page.evaluate(async (id) => (await (await fetch(`/api/pages/${id}`, { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).page.data, topic);

  // ---- Each layout block put in by `/`, and drawn in the editor as the page reads it.
  const page = await signedIn(`/topic/${encodeURIComponent('About ponds')}`);
  const editor = page.locator('.topic-post .ProseMirror');
  await editor.waitFor();
  await editor.getByText('Ponds hold still water.').click();
  await page.keyboard.press('End');
  // Typed first, as a person writes: a key pressed at once after the click could reach the editor before it is told where the cursor went.
  await page.keyboard.type(' Some are deep.');
  await page.keyboard.press('Enter');
  const menu = page.locator('.topic-post .block-menu');
  for (const block of BLOCKS) {
    await page.keyboard.type(`/${block.typed}`);
    await menu.locator('button.chosen strong').filter({ hasText: new RegExp(`^${block.title}$`) }).waitFor();
    await page.keyboard.press('Enter');
    await editor.locator(block.drawn).first().waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${block.title} drawn in the editor (${block.drawn})`);
    });
  }
  await page.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 20000 });
  const body = (await kept(page)).body;
  for (const fence of ['```columns', '```section', '```cards', '```button', '```gallery', '```component', '```form']) expect(`the page keeps ${fence} as Markdown`, body.includes(fence));
  expect('three columns kept as three', /```columns\n### One\nWhat it says\.\n---\n### Two/.test(body));
  // The gallery given the page's own picture, by any door that writes it: the page takes it in.
  await cli('record', 'set', topic, `body=${body.replace('attachment:ratt_picture', `attachment:${picture}`)}`);
  await editor.locator('.laid-gallery img').first().waitFor();
  // The line the caret was in after the last block is no part of what was saved, so it went with the change, and the
  // caret with it into the form's text, shown to be written (`write/drawn.ts`): Escape draws it again.
  if ((await editor.locator('.laid-form').count()) === 0) await page.keyboard.press('Escape');
  const columns = await editor.locator('.laid-columns[data-count="3"] .laid-column').evaluateAll((all) => all.map((one) => Math.round(one.getBoundingClientRect().top)));
  expect(`three columns side by side in the editor (${columns})`, columns.length === 3 && new Set(columns).size === 1);
  await editor.locator('.laid-component iframe.laid-embed-frame').waitFor();
  await page.frameLocator('.topic-post .laid-component iframe.laid-embed-frame').locator('[data-component="card"]').waitFor();
  await page.frameLocator('.topic-post .laid-form iframe.laid-embed-frame').locator('form input[name="email"]').waitFor();
  await page.screenshot({ path: shot(`editor-${scheme}`), fullPage: true });

  // ---- The Page group of Details: the template that ships, the widest width, the title over the cover, the header's colour.
  const pane = (await openPane(page, 'details', 'Details opened')).getByRole('region', { name: 'Page', exact: true });
  await pane.getByLabel('Template', { exact: true }).selectOption('article-page');
  const settled = async (field, want) => {
    for (let tries = 0; tries < 200; tries += 1) if ((await kept(page))[field] === want) return;
    throw new Error(`expected ${field} kept as ${want}; it is ${(await kept(page))[field]}`);
  };
  await settled('page_template', 'article-page');
  await pane.getByLabel('Width', { exact: true }).selectOption('width.wide');
  await settled('page_width', 'width.wide');
  await pane.getByLabel('Cover', { exact: true }).selectOption('title');
  await settled('page_hero', 'title');
  await pane.getByLabel('Header colour', { exact: true }).selectOption('color.accent');
  await settled('page_backgrounds', 'header=color.accent');
  const offered = await pane.getByLabel('Width', { exact: true }).locator('option').allTextContents();
  expect(`the widths the library's tokens offer (${offered})`, offered.join('|') === "The template's|narrow (600px)|reading (760px)|wide (1040px)|The whole width");
  await page.screenshot({ path: shot(`pagetab-${scheme}`) });

  // ---- The Design page's Preview of the site, which draws the page as its settings say.
  const design = await signedIn('/ponds/design');
  await design.getByRole('heading', { name: 'Ponds design', level: 1 }).waitFor();
  await design.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
  const site = design.getByRole('region', { name: 'Site' });
  const opening = design.context().waitForEvent('page');
  await site.getByRole('button', { name: 'Preview the page /about', exact: true }).click();
  const live = await opening;
  live.on('pageerror', (err) => problems.push(`live: ${err.message}`));
  await live.waitForLoadState();
  /** Every block drawn on a page of the site as the page's settings say, at its width. */
  const drawnOn = async (on, what) => {
    await on.locator('.page-hero[data-hero="title"] h1').filter({ hasText: 'About ponds' }).waitFor();
    expect(`${what}: drawn in the template the page chose`, (await on.locator('[data-component="article-page"]').count()) === 1);
    expect(`${what}: the title said once`, (await on.locator('h1').count()) === 1);
    for (const block of BLOCKS) expect(`${what}: ${block.title} drawn`, (await on.locator(block.drawn).count()) > 0);
    expect(`${what}: the component drawn by the site`, (await on.locator('.laid-component [data-component="card"]').count()) === 1);
    expect(`${what}: the form a form`, (await on.locator('.laid-form form input[name="email"]').count()) === 1);
    const header = await on.locator('header').first().evaluate((one) => getComputedStyle(one).backgroundColor);
    const accent = await on.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--color-accent').trim());
    expect(`${what}: the header in the accent (${header}, ${accent})`, accent !== '' && header !== 'rgba(0, 0, 0, 0)');
    const shown = await on.locator('.laid-gallery img').first().evaluate((img) => (img.complete ? img.naturalWidth : 0));
    expect(`${what}: the gallery's picture written beside the page (${shown})`, shown === 320);
  };
  await drawnOn(live, 'the preview');
  const wide = await live.locator('.topic-article').evaluate((one) => one.getBoundingClientRect().width);
  expect(`the words as wide as the widest width (${wide})`, wide > 800);
  await live.screenshot({ path: shot(`preview-desktop-${scheme}`), fullPage: true });
  const livePhone = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme });
  await livePhone.goto(live.url());
  await drawnOn(livePhone, 'the preview on a phone');
  await livePhone.screenshot({ path: shot(`preview-phone-${scheme}`), fullPage: true });

  // ---- Published, and the page opened from the folder it was written to, at a desktop's width and a phone's.
  await site.getByRole('button', { name: 'Publish', exact: true }).click();
  await design.locator('.site-published').waitFor();
  const index = (await under(data, join('ponds', 'site', 'about', 'index.html'))) ?? (await under(home, join('ponds', 'site', 'about', 'index.html')));
  expect('the page published', index !== null && (await stat(index)).isFile());
  const folder = index.replace(/[\\/]about[\\/]index\.html$/, '');
  const host = createServer(async (asked, answer) => {
    const path = decodeURIComponent(new URL(asked.url, 'http://here').pathname);
    const file = join(folder, path.endsWith('/') ? `${path}index.html` : path);
    if (!file.startsWith(folder)) return void answer.writeHead(404).end();
    const read = await readFile(file).catch(() => null);
    if (read === null) return void answer.writeHead(404).end();
    answer.writeHead(200, { 'content-type': KINDS[extname(file)] ?? 'application/octet-stream' }).end(read);
  });
  await new Promise((listening) => host.listen(0, '127.0.0.1', listening));
  const served = `http://127.0.0.1:${host.address().port}`;
  for (const [width, height, light] of [[1440, 960, scheme], [390, 844, other]]) {
    const opened = await browser.newPage({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500, colorScheme: light });
    const errors = [];
    opened.on('pageerror', (err) => errors.push(err.message));
    opened.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
    await opened.goto(`${served}/about/`);
    await drawnOn(opened, `published at ${width}`);
    const columns = await opened.locator('.laid-columns[data-count="3"] .laid-column').evaluateAll((all) => all.map((one) => Math.round(one.getBoundingClientRect().left)));
    if (width < 500) {
      expect(`the columns one over another on a phone (${columns})`, new Set(columns).size === 1);
      const past = await opened.evaluate(() => [...document.querySelectorAll('.laid:not(.laid-section), .page-hero, .topic-article')].filter((one) => one.getBoundingClientRect().right > innerWidth + 1).map((one) => one.className));
      expect(`nothing wider than the phone (${past})`, past.length === 0);
      const crowded = await pageCrowded(opened, '.topic-article');
      expect(`nothing crowded at 390 wide (${crowded.join('; ')})`, crowded.length === 0);
    } else expect(`the columns side by side (${columns})`, new Set(columns).size === 3);
    expect(`no script errors on the published page (${errors.join('; ')})`, errors.length === 0);
    await opened.screenshot({ path: shot(`published-${width < 500 ? 'phone' : 'desktop'}-${light}`), fullPage: true });
    await opened.close();
  }
  host.close();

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
console.log(`pagelayout: all good; pictures in ${out}`);
