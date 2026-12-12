// A website made of a project's screens (D7), by the files and by the
// boxes: the home screen framed again at each breakpoint from the canvas,
// a padding set on the tablet frame and seen there and not on the desktop
// one; on the Site tab, pages added at their routes and a post page bound
// to the posts table by its slug; the site opened live as the factory
// serves it, the blog listing the real records, a form refused in its
// sentence and then kept as a record of its table; its own address
// opened by somebody not signed in, sent on to it once they sign in; then the site
// published, and its index.html opened from the folder it was written to:
// no script errors, headings in order, its language said. The Site tab in
// the other scheme too, and at a phone's width nothing over anything else.
//
//   DAEMON=../target/debug/factory node scripts/designsite.mjs [out-dir]
//
// Shop is given the design library that ships (`design init`), two tables
// (posts with two records, and leads), and four screens written as an
// agent would. The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a website made of the screens (`docs/working/design.md`, *Websites*), by the
// files and by the boxes: the home screen framed at each breakpoint by Alt+B, the
// tablet frame 768 wide; a padding set on the hero in the tablet frame written at
// `tablet` and drawn there (and on the phone frame, from the widest down) while
// the desktop frame keeps its own, the field marked. On the Site tab, a site made,
// pages added at their routes, a post page bound to the posts table by its slug; a
// route twice refused in its sentence. The live preview listing the real records
// and a post's page drawn from its record; the contact form refused in its
// sentences by the page's script, then sent and kept as a record of leads, seen in
// the client's table. The site's own address (`/sites/shop?from=mail`) opened
// signed out: signed in there, sent on to the site with its query (card 1288).
// Publish, then the published `index.html` opened from the folder: no script
// errors, headings in order, `lang` said, no script; the published contact page's
// form refusing in its sentence. The Site tab in the other scheme; nothing crowded
// at 390 wide.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, stat, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designsite-data');
const home = join(out, 'designsite-home');
const scheme = process.env.SCHEME ?? 'dark';
const other = scheme === 'dark' ? 'light' : 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const TABLES = blueprint({
  name: 'site-tables',
  holds: ['projects'],
  steps: [
    { key: 'posts', do: 'collection.ensure', with: { name: 'posts', fields: { title: { type: 'text', required: true }, slug: { type: 'text' }, body: { type: 'text' } } } },
    { key: 'leads', do: 'collection.ensure', with: { name: 'leads', fields: { email: { type: 'text' }, agree: { type: 'flag' } } } },
  ],
});
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const HOME_SCREEN = 'design/screens/home.json';
const SITE = 'design/site.json';
const read = async (path) => (await cli('file', 'read', 'shop', path)).stdout;
const put = async (path, value) => {
  const file = join(out, `designsite-${path.replaceAll('/', '-')}`);
  await writeFile(file, `${JSON.stringify(value, null, 2)}\n`);
  await cli('file', 'write', 'shop', path, '--from', file);
};
const find = (node, id) => (node.id === id ? node : (node.children ?? []).map((child) => find(child, id)).find(Boolean));
/** A file once it is as `want` says, read again until it is (each read a command; no waiting else). */
const saved = async (path, want, what) => {
  for (let tries = 0; tries < 300; tries += 1) {
    const text = await read(path).catch(() => null);
    if (text !== null && want(JSON.parse(text))) return JSON.parse(text);
  }
  throw new Error(`expected ${path} to be saved ${what}; it is ${await read(path).catch(() => 'not there')}`);
};
/** The file named `name` under `dir`, wherever it is below. */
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

const screen = (name, title, root) => ({ name, title, device: 'desktop', root });
const SCREENS = {
  home: screen('home', 'Home', {
    id: 'root', kind: 'frame', props: { tag: 'main' }, style: { 'min-height': '100%', background: '{color.surface}', color: '{color.text}' },
    children: [
      { id: 'hero', kind: 'frame', name: 'Hero', props: { tag: 'section' }, style: { padding: '48px', display: 'flex', 'flex-direction': 'column', gap: '{space.4}' },
        children: [
          { id: 'title', kind: 'text', name: 'Title', props: { tag: 'h1', text: 'The shop' }, style: { typography: '{type.heading}' } },
          { id: 'more', kind: 'text', name: 'More', props: { tag: 'h2', text: 'What is new' } },
          { id: 'blog-link', kind: 'text', name: 'Blog link', props: { tag: 'a', href: '/blog', text: 'Read the blog' }, style: { color: '{color.accent}' } },
        ] },
    ],
  }),
  blog: screen('blog', 'Blog', {
    id: 'root', kind: 'frame', props: { tag: 'main' }, style: { padding: '{space.5}' },
    children: [
      { id: 'title', kind: 'text', props: { tag: 'h1', text: 'Blog' } },
      { id: 'list', kind: 'frame', props: { tag: 'ul' }, children: [
        { id: 'item', kind: 'frame', props: { tag: 'li' }, repeat: { table: 'posts', sort: 'title' }, children: [{ id: 'link', kind: 'text', props: { tag: 'a', href: '/blog/{{slug}}', text: '{{title}}' } }] },
      ] },
    ],
  }),
  post: screen('post', 'Post', {
    id: 'root', kind: 'frame', props: { tag: 'main' }, style: { padding: '{space.5}' },
    children: [
      { id: 'title', kind: 'text', props: { tag: 'h1', text: '{{title}}' } },
      { id: 'body', kind: 'text', props: { tag: 'p', text: '{{body}}' } },
    ],
  }),
  contact: screen('contact', 'Contact', {
    id: 'root', kind: 'frame', props: { tag: 'main' }, style: { padding: '{space.5}', display: 'flex', 'flex-direction': 'column', gap: '{space.3}' },
    children: [
      { id: 'title', kind: 'text', props: { tag: 'h1', text: 'Write to us' } },
      { id: 'form', kind: 'form', props: { name: 'contact', table: 'leads', url: 'https://example.com/contact' }, style: { display: 'flex', 'flex-direction': 'column', gap: '{space.2}' }, children: [
        { id: 'email', kind: 'input', props: { name: 'email', label: 'Email', type: 'email', required: true } },
        { id: 'agree', kind: 'checkbox', props: { name: 'agree', label: 'the terms', required: true } },
        { id: 'send', kind: 'submit', props: { text: 'Send' } },
      ] },
    ],
  }),
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'site-tables', '--project', 'shop');
  await cli('record', 'add', 'shop', 'posts', 'title=Hello', 'slug=hello', 'body=The first post.');
  await cli('record', 'add', 'shop', 'posts', 'title=Again', 'slug=again', 'body=The second post.');
  for (const [name, value] of Object.entries(SCREENS)) await put(`design/screens/${name}.json`, value);
  await put('design/canvas.json', { pages: [{ id: 'web', name: 'Web', frames: [{ screen: 'home', x: 0, y: 0 }] }] });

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
  async function signedIn(options, path = '/shop/design') {
    const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme, ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}${path}`);
    await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
    return page;
  }
  const page = await signedIn({});
  await page.locator('iframe[title="Home frame"]').waitFor();
  const board = page.getByRole('application', { name: 'Canvas' });
  const layers = page.getByRole('navigation', { name: 'Layers' });

  // ---- Breakpoints: the home screen framed at each, from the canvas's command.
  await page.locator('[data-frame="home"] [data-frame-label]').click();
  await board.focus();
  await page.keyboard.press('Alt+KeyB');
  await page.locator('iframe[data-screen="home@tablet"]').waitFor();
  await page.locator('iframe[data-screen="home@phone"]').waitFor();
  await saved('design/canvas.json', (canvas) => canvas.pages[0].frames.some((frame) => frame.screen === 'home' && frame.breakpoint === 'tablet'), 'with home framed at tablet');
  const width = async (key) => (await page.locator(`iframe[data-screen="${key}"]`).getAttribute('width')) ?? '';
  expect(`the tablet frame as wide as the tablet breakpoint (${await width('home@tablet')})`, (await width('home@tablet')) === '768');

  // A padding set on the hero in the tablet frame is the tablet's, and the desktop frame keeps its own.
  await layers.locator('li:has(> [data-frame-layer="home@tablet"]) [data-node-layer="hero"]').first().click();
  await page.locator('.edit-selected[data-selected-node="hero"]').waitFor();
  const inspector = page.getByRole('region', { name: 'Inspector' });
  await inspector.locator('.inspect-breakpoint[data-breakpoint="tablet"]').waitFor();
  const padding = inspector.locator('.inspect-field[data-property="padding"]').getByLabel('Padding', { exact: true });
  await padding.fill('8');
  await padding.press('Enter');
  const written = await saved(HOME_SCREEN, (value) => find(value.root, 'hero')?.at?.tablet?.padding === 8, 'with the hero padded 8 at tablet');
  expect('the hero keeps its own padding everywhere else', find(written.root, 'hero').style.padding === '48px');
  await inspector.locator('.inspect-field[data-property="padding"][data-overridden="true"]').waitFor();
  const paddingIn = (key) =>
    page.locator(`iframe[data-screen="${key}"]`).evaluate((frame) => frame.contentWindow.getComputedStyle(frame.contentDocument.querySelector('[data-node="hero"]')).paddingTop);
  // The tablet frame is drawn again from the file as it was saved: waited on by what it shows.
  await page.waitForFunction(() => {
    const frame = document.querySelector('iframe[data-screen="home@tablet"]');
    const hero = frame?.contentDocument?.querySelector('[data-node="hero"]');
    return !!hero && frame.contentWindow.getComputedStyle(hero).paddingTop === '8px';
  });
  expect(`the tablet frame drawn with the tablet's padding (${await paddingIn('home@tablet')})`, (await paddingIn('home@tablet')) === '8px');
  expect(`the desktop frame drawn with its own (${await paddingIn('home')})`, (await paddingIn('home')) === '48px');
  expect(`the phone frame drawn with what the tablet says, from the widest down (${await paddingIn('home@phone')})`, (await paddingIn('home@phone')) === '8px');
  await page.screenshot({ path: join(out, `designsite-breakpoints-${scheme}.png`) });

  // ---- The Site tab: pages at their routes, and a post page bound to the posts table.
  await page.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
  const site = page.getByRole('region', { name: 'Site' });
  // No site yet: a line of what is not here, one of what it would be, and a button sized to its words, not the row's width.
  const none = site.locator('.design-site-none');
  await none.getByText('No site yet', { exact: true }).waitFor();
  const make = site.getByRole('button', { name: 'Make a site', exact: true });
  const [made, held] = [await make.boundingBox(), await none.boundingBox()];
  expect(`Make a site sized to its words, got ${made.width} of ${held.width}`, made.width < held.width / 3);
  await page.screenshot({ path: join(out, `designsite-none-${scheme}.png`) });
  await make.click();
  await saved(SITE, (value) => value.pages?.length === 1, 'with its first page');
  const firstPage = site.locator('.site-page[data-route="/"]');
  await firstPage.getByLabel('Screen', { exact: true }).fill('home');
  await firstPage.getByLabel('Screen', { exact: true }).press('Enter');
  await saved(SITE, (value) => value.pages[0].screen === 'home', 'with home at /');
  const add = async (route, drawn) => {
    await site.getByLabel('New route', { exact: true }).fill(route);
    await site.getByLabel('Its screen', { exact: true }).fill(drawn);
    await site.getByRole('button', { name: 'Add page', exact: true }).click();
    await site.locator(`.site-page[data-route="${route}"]`).waitFor();
  };
  await add('/blog', 'blog');
  await add('/contact', 'contact');
  await add('/blog/:slug', 'post');
  const post = site.locator('.site-page[data-route="/blog/:slug"]');
  await post.getByLabel('Table', { exact: true }).fill('posts');
  await post.getByLabel('Table', { exact: true }).press('Enter');
  await post.getByLabel('Title', { exact: true }).fill('{{title}}');
  await post.getByLabel('Title', { exact: true }).press('Enter');
  await saved(SITE, (value) => value.pages.find((one) => one.route === '/blog/:slug')?.data?.table === 'posts' && value.pages.find((one) => one.route === '/blog/:slug')?.data?.by === 'slug', 'with the post page drawn from posts by its slug');
  // A route that is no route is refused in its sentence, and nothing is written.
  await add('/blog', 'blog').catch(() => undefined);
  await site.locator('.design-wrong').filter({ hasText: 'Two pages are `/blog`' }).waitFor();
  await site.getByRole('button', { name: 'Add link', exact: true }).click();
  await saved(SITE, (value) => value.nav?.length === 1, 'with a link in its navigation');
  await page.screenshot({ path: join(out, `designsite-site-${scheme}.png`) });

  // ---- Live: the site as the factory serves it, the real records drawn, and a form kept in its table.
  await site.getByRole('button', { name: 'Live preview', exact: true }).click();
  const link = site.locator('.site-preview-link');
  await link.waitFor();
  const way = await link.getAttribute('href');
  const live = await browser.newPage({ colorScheme: scheme });
  live.on('pageerror', (err) => problems.push(`live: ${err.message}`));
  await live.goto(`${url}${way}blog/`);
  await live.locator('a', { hasText: 'Hello' }).waitFor();
  await live.locator('a', { hasText: 'Again' }).waitFor();
  await live.locator('a', { hasText: 'Hello' }).click();
  await live.getByRole('heading', { name: 'Hello', level: 1 }).waitFor();
  await live.getByText('The first post.').waitFor();
  await live.goto(`${url}${way}contact/`);
  await live.getByLabel('Email').fill('ada');
  await live.getByRole('button', { name: 'Send', exact: true }).click();
  await live.locator('[data-field="email"] [data-says]').filter({ hasText: 'Email is no email address: write it like name@example.com.' }).waitFor();
  await live.locator('[data-field="agree"] [data-says]').filter({ hasText: 'Tick the terms.' }).waitFor();
  await live.screenshot({ path: join(out, `designsite-live-refused-${scheme}.png`) });
  await live.getByLabel('Email').fill('ada@example.com');
  await live.getByLabel('the terms').check();
  await live.getByRole('button', { name: 'Send', exact: true }).click();
  await live.getByRole('status').filter({ hasText: 'Thank you: it was sent.' }).waitFor();
  const leads = (await cli('record', 'list', 'shop', 'leads')).stdout;
  expect(`the form kept as a record of leads (${leads})`, leads.includes('ada@example.com'));
  // The site's own address opened by somebody not signed in: they sign in, and are sent on to the site with what
  // its address asked after its `?` (card 1288), not left at the client's page.
  const stranger = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const outside = await stranger.newPage();
  outside.on('pageerror', (err) => problems.push(`outside: ${err.message}`));
  await outside.goto(`${url}/sites/shop?from=mail`);
  await outside.getByLabel('Email').fill('ada@example.com');
  await outside.getByLabel('Password').fill('correct horse');
  await outside.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await outside.getByRole('heading', { name: 'The shop', level: 1 }).waitFor();
  const landed = new URL(outside.url());
  expect(`signed in, to be sent on to the site with its query, got ${outside.url()}`, landed.pathname.startsWith('/sites/in/') && landed.searchParams.get('from') === 'mail');
  await outside.screenshot({ path: join(out, `designsite-sent-on-${scheme}.png`) });
  await stranger.close();
  // And the record seen in the client, in its table.
  await page.goto(`${url}/shop/leads`);
  await page.getByText('ada@example.com').first().waitFor();
  await page.goto(`${url}/shop/design`);
  await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();

  // ---- Publish, then the published index.html opened from the folder it was written to.
  await page.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
  await page.getByRole('region', { name: 'Site' }).getByRole('button', { name: 'Publish', exact: true }).click();
  const told = page.locator('.site-published');
  await told.waitFor();
  expect(`it says what it published (${await told.textContent()})`, /Published \d+ files to site\//.test((await told.textContent()) ?? ''));
  const index = (await under(data, join('shop', 'site', 'index.html'))) ?? (await under(home, join('shop', 'site', 'index.html')));
  expect('the published index.html is in the project', index !== null && (await stat(index)).isFile());
  const opened = await browser.newPage({ colorScheme: scheme });
  const errors = [];
  opened.on('pageerror', (err) => errors.push(err.message));
  opened.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
  await opened.goto(pathToFileURL(index).href);
  await opened.getByRole('heading', { name: 'The shop', level: 1 }).waitFor();
  const levels = await opened.evaluate(() => [...document.querySelectorAll('h1, h2, h3, h4, h5, h6')].map((one) => Number(one.tagName.slice(1))));
  const inOrder = levels.length > 0 && levels[0] === 1 && levels.every((level, at) => at === 0 || level <= levels[at - 1] + 1);
  expect(`the published page's headings in order (${levels.join(', ')})`, inOrder);
  expect('the published page says its language', (await opened.locator('html').getAttribute('lang')) === 'en');
  expect('the published page loads no framework: no script but a node needs', (await opened.locator('script').count()) === 0);
  const contact = pathToFileURL(index.replace(/index\.html$/, 'contact/index.html')).href;
  await opened.goto(contact);
  await opened.getByLabel('Email').fill('nobody');
  await opened.getByRole('button', { name: 'Send', exact: true }).click();
  await opened.locator('[data-field="email"] [data-says]').filter({ hasText: 'Email is no email address' }).waitFor();
  expect(`no script errors on the published pages (${errors.join('; ')})`, errors.length === 0);
  await opened.screenshot({ path: join(out, `designsite-published-${scheme}.png`) });

  // ---- The Site tab in the other scheme, and at a phone's width nothing over anything else.
  const second = await signedIn({ colorScheme: other });
  await second.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
  await second.locator('.site-page[data-route="/blog/:slug"]').waitFor();
  await second.screenshot({ path: join(out, `designsite-site-${other}.png`) });
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.getByRole('tablist', { name: 'Design' }).getByRole('tab', { name: 'Site', exact: true }).click();
  await phone.locator('.site-page[data-route="/blog/:slug"]').waitFor();
  const wrongs = await pageCrowded(phone, '.design-site');
  expect(`nothing crowded at 390 wide (${wrongs.join('; ')})`, wrongs.length === 0);
  await phone.screenshot({ path: join(out, `designsite-phone-${scheme}.png`) });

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
console.log(`designsite: all good; pictures in ${out}`);
