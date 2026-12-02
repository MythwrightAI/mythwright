// A library's document as a page with a topic's interface (`views/docpage.tsx`): its top row (where it is at the
// left, how saving stands by its name; words then icons at the right, the gear last; no Write, Page or Save); the
// gear opening the drawer at Details, Comments and History; what is typed saved by itself a second after typing
// stops, and as the page is left for another, but nothing where its file was never read; its source an explicit choice (Source at the top row), written in and
// saved the same way, and pressed again to go back; Preview as published from Details; a comment said in the
// drawer's Comments; and all of it at a phone's width, nothing past the screen's edge.
//
//   DAEMON=../target/debug/factory node scripts/docpage.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'docpage-data');
const home = join(out, 'docpage-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'guides'), { recursive: true });
  await writeFile(join(docs, 'welcome.md'), '# Welcome\n\nStart with [installing it](guides/install.md).\n');
  await writeFile(join(docs, 'guides', 'install.md'), '# Installing it\n\nRun the installer.\n');
  await writeFile(join(docs, 'guides', 'what-the-workshop-keeps-on-its-longest-shelves.md'), '# Shelves\n\nWhat is kept.\n');
  await cli('apply', 'std/docs', '--project', 'shop');
  const onDisk = (name) => readFile(join(docs, name), 'utf8');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  globalThis.lastPage = page;
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const until = async (what, read, ok) => {
    let last;
    for (let tries = 0; tries < 200; tries += 1) {
      last = await read().catch((err) => `unread: ${err.message}`);
      if (ok(last)) return last;
      await page.waitForTimeout(50);
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(last)}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ---- Its top row, as a topic's.
  await page.goto(`${url}/shop/docs/welcome.md`);
  const top = page.locator('.doc-top');
  const text = page.locator('.doc-body .writer .ProseMirror');
  await text.getByText('Start with', { exact: false }).waitFor();
  expect('no Write, Source and Page to choose between', (await page.locator('.doc-page').getByRole('tab').count()) === 0);
  expect('no Save', (await page.locator('.doc-page').getByRole('button', { name: 'Save', exact: true }).count()) === 0);
  expect('its name the page\'s heading, at the left of its top row', (await top.getByRole('heading', { name: 'welcome.md', exact: true }).count()) === 1);
  const acts = await top.locator('.topic-head-acts > button').evaluateAll((all) => all.map((one) => (one.classList.contains('icon') ? 'icon:' : 'word:') + (one.getAttribute('aria-label') ?? one.textContent.trim())));
  const words = acts.filter((one) => one.startsWith('word:'));
  expect(`words before icons in its top row, got ${acts.join(', ')}`, acts.slice(0, words.length).every((one) => one.startsWith('word:')));
  expect(`Source a word of its top row, got ${acts.join(', ')}`, words.includes('word:Source'));
  expect(`the gear last, got ${acts.join(', ')}`, acts.at(-1) === 'icon:Details, comments and history');
  for (const icon of ['Appearance', 'Copy link', 'Pin']) expect(`${icon} among its icons, got ${acts.join(', ')}`, acts.some((one) => one.endsWith(`:${icon}`)));
  // Neutral greys: nothing of the row in the accent's colour.
  const accent = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--accent').trim());
  const coloured = await top.evaluate((row, accent) => {
    const probe = document.createElement('span');
    probe.style.color = accent;
    document.body.append(probe);
    const said = getComputedStyle(probe).color;
    probe.remove();
    return [...row.querySelectorAll('button, a, h1, span')].filter((one) => getComputedStyle(one).color === said).map((one) => one.textContent);
  }, accent);
  expect(`nothing of the top row in the accent's colour, got ${coloured.join(', ')}`, coloured.length === 0);
  await page.screenshot({ path: `${out}/docpage-1-top.png` });

  // ---- Written in place: what is typed saves itself a second after typing stops, the mark by its name saying so.
  const saved = top.locator('.topic-saved');
  expect('nothing said of saving before anything is typed', (await saved.textContent()) === '');
  await text.locator('p', { hasText: 'Start with' }).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' Then read the guides.');
  await until('the mark to say it is saving', () => saved.textContent(), (said) => said === 'Saving…' || said === 'Saved');
  await until('the mark to say Saved', () => saved.textContent(), (said) => said === 'Saved');
  expect('what was typed on disk', (await onDisk('welcome.md')).includes('Then read the guides.'));
  expect('the tab not marked unsaved', (await page.locator('.tab-edited').count()) === 0);
  await page.screenshot({ path: `${out}/docpage-2-saved.png` });

  // And as the page is left for another, before a second has gone by.
  await page.keyboard.type(' Left at once.');
  await text.getByRole('link', { name: 'installing it' }).click({ modifiers: [] });
  await page.locator('.doc-top h1', { hasText: 'install.md' }).waitFor();
  expect('nothing asked as it was left', (await page.locator('.modal').count()) === 0);
  await until('what was typed as it was left to be on disk', () => onDisk('welcome.md'), (said) => said.includes('Left at once.'));
  await page.locator('.tab', { hasText: 'welcome.md' }).click();
  await top.locator('h1', { hasText: 'welcome.md' }).waitFor();
  await text.getByText('Left at once.', { exact: false }).waitFor();

  // ---- The gear: the drawer, at Details, then Comments and History.
  const gear = top.getByRole('button', { name: 'Details, comments and history', exact: true });
  await gear.click();
  const drawer = page.locator('.drawer[data-rest]');
  await drawer.locator('.doc-drawer').waitFor();
  expect('its drawer to have Details, Comments and History', (await drawer.getByRole('tab').evaluateAll((all) => all.map((one) => one.querySelector('.tab-named')?.firstChild?.textContent))).join(', ') === 'Details, Comments, History');
  expect('its drawer at Details first', (await drawer.getByRole('tab', { selected: true }).getAttribute('data-tab')) === 'details');
  const details = drawer.locator('.doc-details');
  expect('Details to say where it is', (await details.locator('code').first().textContent()) === 'docs/welcome.md');
  for (const doing of ['Preview as published', 'Duplicate', 'Export as Markdown', 'Copy path', 'Copy link', 'Delete this file…']) {
    expect(`${doing} among what can be done with it`, (await details.getByRole('button', { name: doing, exact: true }).count()) === 1);
  }
  expect('the gear in sight beside the drawer, marked open', (await gear.getAttribute('aria-expanded')) === 'true');
  await page.screenshot({ path: `${out}/docpage-3-details.png` });
  await drawer.getByRole('tab', { name: /^Comments/ }).click();
  const box = drawer.getByLabel('Add a comment');
  await box.fill('Does this cover Windows?');
  await box.press('Enter');
  await drawer.locator('.doc-comments .comment', { hasText: 'Does this cover Windows?' }).waitFor();
  await until('the Comments tab to count it', () => drawer.getByRole('tab', { name: /^Comments/ }).textContent(), (said) => said.includes('(1)'));
  await page.screenshot({ path: `${out}/docpage-4-comments.png` });
  await drawer.getByRole('tab', { name: 'History', exact: true }).click();
  await drawer.locator('.journey').waitFor();
  // Put away by the gear, and opened again where it was left.
  await gear.click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await gear.click();
  await drawer.locator('.journey').waitFor();
  await drawer.getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ---- Its source, chosen, written in, saved by itself, and left again.
  const source = top.getByRole('button', { name: 'Source', exact: true });
  await source.click();
  const code = page.locator('.doc-body .cm-content');
  await code.getByText('# Welcome').waitFor();
  expect('Source pressed while it shows', (await source.getAttribute('aria-pressed')) === 'true');
  await code.click();
  await page.keyboard.press('Control+End');
  await page.keyboard.type('\nWritten as its source.');
  await until('the source saved by itself', () => onDisk('welcome.md'), (said) => said.includes('Written as its source.'));
  await page.screenshot({ path: `${out}/docpage-5-source.png` });
  await source.click();
  await text.getByText('Written as its source.').waitFor();

  // ---- Seen as the page it would be published as, from Details, and back by Preview at the top row.
  await gear.click();
  await drawer.getByRole('tab', { name: 'Details', exact: true }).click();
  await drawer.getByRole('button', { name: 'Preview as published', exact: true }).click();
  await page.locator('.doc-body .page-frame').waitFor();
  await drawer.getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const preview = top.getByRole('button', { name: 'Preview', exact: true });
  expect('Preview pressed at the top row while it is seen so', (await preview.getAttribute('aria-pressed')) === 'true');
  await preview.click();
  await text.waitFor();
  expect('no Preview once it is written in again', (await preview.count()) === 0);

  // ---- At a phone's width: nothing past the screen's edge, and the gear's drawer has the screen.
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await until('nothing of the document past a phone\'s edge', () => page.evaluate(() => {
    const row = document.querySelector('.doc-top');
    const past = [...row.querySelectorAll('button, h1, .topic-saved')].filter((one) => one.getBoundingClientRect().right > window.innerWidth + 0.5 || one.getBoundingClientRect().left < -0.5);
    return document.documentElement.scrollWidth <= window.innerWidth && row.scrollWidth <= row.clientWidth && past.length === 0;
  }), Boolean);
  await page.screenshot({ path: `${out}/docpage-6-phone.png` });
  // A document called at length, at each width: its row wraps, nothing of it lies over anything else of it or past
  // the window's edge.
  for (const width of [1280, 900, 600, 390]) {
    await page.setViewportSize({ width, height: 844 });
    await page.goto(`${url}/shop/docs/guides/what-the-workshop-keeps-on-its-longest-shelves.md`);
    await page.locator('.doc-body .writer .ProseMirror h1', { hasText: 'Shelves' }).waitFor();
    const wrong = await page.evaluate(() => {
      const row = document.querySelector('.doc-top');
      const all = [...row.querySelectorAll('.doc-where > *, .topic-head-acts > *')].filter((one) => one.getClientRects().length > 0).map((one) => [one.className || one.tagName, one.getBoundingClientRect()]);
      const found = [];
      if (document.documentElement.scrollWidth > window.innerWidth) found.push('the page scrolls sideways');
      for (const [what, at] of all) if (at.right > window.innerWidth + 0.5 || at.left < -0.5) found.push(`${what} past the edge`);
      for (let a = 0; a < all.length; a += 1) {
        for (let b = a + 1; b < all.length; b += 1) {
          const [one, other] = [all[a][1], all[b][1]];
          if (Math.min(one.right, other.right) - Math.max(one.left, other.left) > 0.5 && Math.min(one.bottom, other.bottom) - Math.max(one.top, other.top) > 0.5) found.push(`${all[a][0]} over ${all[b][0]}`);
        }
      }
      return found;
    });
    expect(`the top row of a document called at length whole at ${width} wide, but: ${wrong.join('; ')}`, wrong.length === 0);
  }
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({ path: `${out}/docpage-6-phone-long.png` });
  await gear.click();
  await drawer.locator('.doc-drawer').waitFor();
  const wide = await drawer.boundingBox();
  expect(`the drawer to have the phone's width, got ${wide.width}`, wide.width >= 370);
  await page.screenshot({ path: `${out}/docpage-7-phone-drawer.png` });

  expect(`no errors on the page, got ${problems.join('; ')}`, problems.length === 0);
  // ── Left before its file was read, its file is as it was ──
  const unread = await context.newPage();
  const kept = () => readFile(join(docs, 'guides', 'install.md'), 'utf8');
  const before = await kept();
  const wrote = [];
  unread.on('request', (request) => request.method() === 'PUT' && request.url().includes('/projects/shop/file') && wrote.push(request.postData()));
  let asked = 0;
  await unread.goto(`${url}/shop/docs/welcome.md`);
  await unread.locator('.tab', { hasText: 'welcome.md' }).first().waitFor();
  await unread.route(/\/api\/projects\/shop\/file\?/, () => void (asked += 1));
  await unread.goto(`${url}/shop/docs/guides/install.md`);
  for (let nth = 0; nth < 200 && asked === 0; nth += 1) await unread.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
  await unread.locator('.tab', { hasText: 'install.md' }).first().waitFor();
  await unread.locator('.tab', { hasText: 'welcome.md' }).first().click();
  await unread.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await unread.goto('about:blank');
  if (asked === 0) throw new Error('expected its file to be asked for and not answered');
  if (wrote.length > 0 || (await kept()) !== before) throw new Error(`expected nothing written to a file that was never read, got ${JSON.stringify(wrote)}`);

  await browser.close();
  console.log('docpage: a document with a topic\'s top row and drawer, written in place and saved by itself, on a wide screen and a phone\'s');
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/docpage-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
