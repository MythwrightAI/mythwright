// A topic as a page of a project's site (card 713), by the boxes and by
// the files: on the Design page's Site tab, a page added that draws a topic
// and one that draws a wiki, each given the template that ships; each
// opened by its Preview as the factory serves the site live: the template's
// header with the site's name and navigation, the topic drawn as the client
// draws it (its heading, its list, its table, its picture, its sources), a
// simulation of the project's running in its frame with no origin of the
// page's (its own script ran there), and no script on the page; the wiki's
// page with its tree and the page shown marked. Then the site published and
// the topic's page opened from the folder it was written to: the same, the
// simulation running from beside it, no script errors and nothing crowded
// at a phone's width. In the other scheme too.
//
//   DAEMON=../target/debug/factory node scripts/designtopic.mjs [out-dir]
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
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designtopic-data');
const home = join(out, 'designtopic-home');
const scheme = process.env.SCHEME ?? 'dark';
const other = scheme === 'dark' ? 'light' : 'dark';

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
const SITE = 'design/site.json';
const read = async (path) => (await cli('file', 'read', 'ponds', path)).stdout;
const write = async (path, text) => {
  const file = join(out, `designtopic-${path.replaceAll('/', '-')}`);
  await writeFile(file, text);
  await cli('file', 'write', 'ponds', path, '--from', file);
};
/** A file once it is as `want` says, read again until it is (each read a command; no waiting else). */
const saved = async (path, want, what) => {
  for (let tries = 0; tries < 300; tries += 1) {
    const text = await read(path).catch(() => null);
    if (text !== null && want(JSON.parse(text))) return JSON.parse(text);
  }
  throw new Error(`expected ${path} to be saved ${what}; it is ${await read(path).catch(() => 'not there')}`);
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

// A simulation as an agent makes one: a page that stands alone, its script beside it, which says it ran.
const SIM = `<!doctype html><html><head><style>body { margin: 0; font: 15px system-ui; background: #e0f2fe; color: #0c4a6e; } #pond { padding: 24px; }</style></head>
<body><div id="pond">The water is still.</div><script src="flow.js"></script></body></html>
`;
const FLOW = `document.getElementById('pond').textContent = 'The water flows downhill, ' + (2 + 3) + ' litres a second.';\ndocument.body.dataset.flowing = 'yes';\n`;
/** What a host says each kind of file is. */
const KINDS = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.png': 'image/png', '.xml': 'application/xml', '.txt': 'text/plain' };
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAABgAAAAQCAIAAACDRijCAAAAGklEQVR4nGPQyDtBFcQwatCoQaMGjRpEGQIAArMNH6rDojAAAAAASUVORK5CYII=', 'base64');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Ponds');
  await cli('design', 'init', 'ponds');
  await write('sims/flow.html', SIM);
  await write('sims/flow.js', FLOW);
  await write('design/screens/home.json', `${JSON.stringify({ name: 'home', title: 'Home', device: 'desktop', root: { id: 'root', kind: 'frame', props: { tag: 'main' }, children: [{ id: 'title', kind: 'text', props: { tag: 'h1', text: 'Ponds' } }] } }, null, 2)}\n`);
  const made = async (...args) => JSON.parse((await cli('page', 'make', '--discussion', ...args, '--json')).stdout).id;
  const guide = await made('Pond guide', '--body', 'Start here: every pond begins with a hole.');
  await made('Setting up', '--body', 'Dig, then line it, then fill it.', '--under', guide);
  const about = await made('About ponds', '--body', 'Words.', '--project', 'ponds');
  const pictureFile = join(out, 'designtopic-pond.png');
  await writeFile(pictureFile, PNG);
  await cli('record', 'attach', about, pictureFile);
  const listed = JSON.parse((await cli('record', 'attachments', about, '--json')).stdout);
  const picture = (Array.isArray(listed) ? listed : listed.attachments)[0].id;
  const BODY = [
    '# How water moves',
    '',
    `Water runs from [the guide's hole](topic:${guide}) downhill, **always**.[^1]`,
    '',
    '- rain falls',
    '- the pond fills',
    '',
    '| Month | Litres |',
    '|---|--:|',
    '| May | 120 |',
    '| June | 80 |',
    '',
    `![A pond, seen from above](attachment:${picture})`,
    '',
    '[Simulation: flow](/ponds/repo/sims/flow.html?h=200)',
    '',
    '[^1]: Seen at the pond, in May.',
  ].join('\n');
  await cli('record', 'set', about, `body=${BODY}`);
  await write(SITE, `${JSON.stringify({ title: 'Ponds', lang: 'en', url: 'https://ponds.example', pages: [{ route: '/', screen: 'home' }], nav: [{ label: 'Home', to: '/' }] }, null, 2)}\n`);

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
  async function signedIn(options, path = '/ponds/design') {
    const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme, ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}${path}`);
    await page.getByRole('heading', { name: 'Ponds design', level: 1 }).waitFor();
    await page.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
    return page;
  }
  const page = await signedIn({});
  const site = page.getByRole('region', { name: 'Site' });

  // ---- The Site tab: a page that draws a topic, and one that draws a wiki, each in the template that ships.
  const add = async (route, draws, words) => {
    await site.getByLabel('New route', { exact: true }).fill(route);
    await site.getByLabel('It draws', { exact: true }).selectOption(draws);
    await site.getByLabel(draws === 'topic' ? 'Its page' : 'Its wiki', { exact: true }).fill(words);
    await site.getByRole('button', { name: 'Add page', exact: true }).click();
    await site.locator(`.site-page[data-route="${route}"][data-draws="${draws}"]`).waitFor();
  };
  await add('/about', 'topic', about);
  await add('/guide', 'wiki', guide);
  const written = await saved(SITE, (value) => value.pages.length === 3, 'with the topic and the wiki');
  expect(`the topic's page given the template that ships (${JSON.stringify(written.pages[1])})`, JSON.stringify(written.pages[1]) === JSON.stringify({ route: '/about', page: about, template: 'article-page' }));
  expect(`the wiki's too (${JSON.stringify(written.pages[2])})`, written.pages[2].wiki === guide && written.pages[2].template === 'article-page');
  await site.locator('.site-page[data-route="/about"] .site-page-words').filter({ hasText: 'About ponds' }).waitFor();
  await site.locator('.site-page[data-route="/guide"] .site-page-words').filter({ hasText: 'Pond guide and the pages under it' }).waitFor();
  // A template with no slot is refused in its sentence before it is written.
  const template = site.locator('.site-page[data-route="/about"]').getByLabel('Template', { exact: true });
  await template.fill('button');
  await template.press('Enter');
  await site.locator('.design-wrong').filter({ hasText: 'which has no slot for the page\'s words' }).waitFor();
  await template.fill('article-page');
  await template.press('Enter');
  await site.locator('.design-wrong').waitFor({ state: 'detached' });
  // The site's navigation given its two pages, each a link.
  for (const [nth, label, to] of [[1, 'About', '/about'], [2, 'Guide', '/guide']]) {
    await site.getByRole('button', { name: 'Add link', exact: true }).click();
    const link = site.locator('.site-nav-links li').nth(nth);
    await saved(SITE, (value) => value.nav?.length === nth + 1, 'with another link');
    await link.getByLabel('Goes to', { exact: true }).fill(to);
    await link.getByLabel('Goes to', { exact: true }).press('Enter');
    await saved(SITE, (value) => value.nav[nth].to === to, `with a link to ${to}`);
    await link.getByLabel('Label', { exact: true }).fill(label);
    await link.getByLabel('Label', { exact: true }).press('Enter');
    await saved(SITE, (value) => value.nav?.[nth]?.label === label && value.nav[nth].to === to, `with the link ${label}`);
  }
  await page.screenshot({ path: join(out, `designtopic-site-${scheme}.png`) });

  // ---- The topic's page opened by its Preview, as the factory serves the site live.
  const opening = page.context().waitForEvent('page');
  await site.getByRole('button', { name: 'Preview the page /about', exact: true }).click();
  const live = await opening;
  live.on('pageerror', (err) => problems.push(`live: ${err.message}`));
  const said = [];
  live.on('console', (message) => said.push(`${message.type()}: ${message.text()}`));
  await live.waitForLoadState();
  await live.getByRole('heading', { name: 'About ponds', level: 1 }).waitFor();
  expect('the template the page is drawn in', (await live.locator('[data-component="article-page"]').count()) === 1);
  await live.locator('header [data-path="name"]').filter({ hasText: 'Ponds' }).waitFor();
  await live.locator('header nav.site-nav a[aria-current="page"]').filter({ hasText: 'About' }).waitFor();
  await live.locator('.prose-heading.level-1').filter({ hasText: 'How water moves' }).waitFor();
  expect('its list as the client draws it', (await live.locator('.prose-list .prose-item').count()) === 2);
  expect('its table, the figures at the right', (await live.locator('.prose-table td.align-right').first().textContent()) === '120');
  await live.locator(`a.page-link[href="../guide/"]`).filter({ hasText: "the guide's hole" }).waitFor();
  await live.locator('#source-1').filter({ hasText: 'Seen at the pond, in May.' }).waitFor();
  const shown = await live.locator('img.picture-drawn').evaluate((img) => (img.complete ? img.naturalWidth : 0));
  expect(`its picture, read from the topic (${shown} wide)`, shown === 24);
  const frame = live.locator('iframe.live-frame');
  expect('the simulation in a frame with no origin of the page', (await frame.getAttribute('sandbox')) === 'allow-scripts allow-forms allow-modals');
  const running = live.frameLocator('iframe.live-frame').locator('body[data-flowing="yes"]');
  await running.waitFor().catch(async (err) => {
    await live.screenshot({ path: join(out, `designtopic-live-failed-${scheme}.png`), fullPage: true });
    const inside = await Promise.all(live.frames().map(async (one) => `${one.url()}: ${(await one.content().catch(() => '?')).slice(0, 300)}`));
    throw new Error(`${err.message}\nsaid: ${said.join('\n')}\nframes: ${inside.join('\n')}`);
  });
  await live.frameLocator('iframe.live-frame').getByText('The water flows downhill, 5 litres a second.').waitFor();
  expect('the page itself holds no script', (await live.locator('script').count()) === 0);
  const box = await frame.boundingBox();
  expect(`the frame as tall as its link says (${box?.height})`, box !== null && Math.round(box.height) === 200);
  await live.screenshot({ path: join(out, `designtopic-live-${scheme}.png`), fullPage: true });
  // A frame of its own place is drawn by a process of its own, which a whole page's picture leaves out: its own picture.
  await live.locator('.live-among').screenshot({ path: join(out, `designtopic-live-frame-${scheme}.png`) });

  // ---- The wiki: its page under it, the tree in the template beside the words, the page shown marked.
  const wikiPage = await live.context().newPage();
  wikiPage.on('pageerror', (err) => problems.push(`wiki: ${err.message}`));
  await wikiPage.goto(live.url().replace(/about\/?$/, 'guide/setting-up/'));
  await wikiPage.getByRole('heading', { name: 'Setting up', level: 1 }).waitFor();
  await wikiPage.locator('nav.site-pages a[aria-current="page"]').filter({ hasText: 'Setting up' }).waitFor();
  await wikiPage.locator('nav.site-pages a').filter({ hasText: 'Pond guide' }).click();
  await wikiPage.getByRole('heading', { name: 'Pond guide', level: 1 }).waitFor();
  await wikiPage.locator('.topic-pages-line').filter({ hasText: 'Setting up' }).waitFor();
  await wikiPage.screenshot({ path: join(out, `designtopic-wiki-${scheme}.png`) });

  // ---- Published, and the topic's page opened from the folder it was written to, served as plain files as any host would.
  await site.getByRole('button', { name: 'Publish', exact: true }).click();
  const told = page.locator('.site-published');
  await told.waitFor();
  expect(`nothing said to be wrong (${await told.textContent()})`, (await page.locator('.site-notes li').count()) === 0);
  const index = (await under(data, join('ponds', 'site', 'about', 'index.html'))) ?? (await under(home, join('ponds', 'site', 'about', 'index.html')));
  expect('the topic is published as a page of the site', index !== null && (await stat(index)).isFile());
  const folder = index.replace(/[\\/]about[\\/]index\.html$/, '');
  const host = createServer(async (asked, answer) => {
    const path = decodeURIComponent(new URL(asked.url, 'http://here').pathname);
    const file = join(folder, path.endsWith('/') ? `${path}index.html` : path);
    if (!file.startsWith(folder)) return void answer.writeHead(404).end();
    const body = await readFile(file).catch(() => null);
    if (body === null) return void answer.writeHead(404).end();
    answer.writeHead(200, { 'content-type': KINDS[extname(file)] ?? 'application/octet-stream' }).end(body);
  });
  await new Promise((listening) => host.listen(0, '127.0.0.1', listening));
  const served = `http://127.0.0.1:${host.address().port}`;
  const opened = await browser.newPage({ colorScheme: scheme });
  const errors = [];
  opened.on('pageerror', (err) => errors.push(err.message));
  opened.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
  await opened.goto(`${served}/about/`);
  await opened.getByRole('heading', { name: 'About ponds', level: 1 }).waitFor();
  expect('the published page holds no script', (await opened.locator('script').count()) === 0);
  await opened.frameLocator('iframe.live-frame').locator('body[data-flowing="yes"]').waitFor();
  const published = await opened.locator('img.picture-drawn').evaluate((img) => (img.complete ? img.naturalWidth : 0));
  expect(`the picture written beside it (${published} wide)`, published === 24);
  expect(`no script errors on the published page (${errors.join('; ')})`, errors.length === 0);
  await opened.screenshot({ path: join(out, `designtopic-published-${scheme}.png`), fullPage: true });
  await opened.locator('.live-among').screenshot({ path: join(out, `designtopic-published-frame-${scheme}.png`) });
  const narrow = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: other });
  await narrow.goto(`${served}/about/`);
  await narrow.getByRole('heading', { name: 'About ponds', level: 1 }).waitFor();
  const wide = await narrow.evaluate(() => document.documentElement.scrollWidth);
  expect(`the published page no wider than a phone (${wide})`, wide <= 390);
  await narrow.screenshot({ path: join(out, `designtopic-published-phone-${other}.png`), fullPage: true });
  host.close();

  // ---- The Site tab in the other scheme, and at a phone's width nothing over anything else.
  const second = await signedIn({ colorScheme: other });
  await second.locator('.site-page[data-route="/guide"]').waitFor();
  await second.screenshot({ path: join(out, `designtopic-site-${other}.png`) });
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.locator('.site-page[data-route="/guide"]').waitFor();
  const wrongs = await pageCrowded(phone, '.design-site');
  expect(`nothing crowded at 390 wide (${wrongs.join('; ')})`, wrongs.length === 0);
  await phone.screenshot({ path: join(out, `designtopic-phone-${scheme}.png`) });

  expect(`no errors on the page (${problems.join('; ')})`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`designtopic: all good; pictures in ${out}`);
