// An agent named on a library's document, opened as a page (card 1244).
//
//   DAEMON=../target/debug/factory node scripts/docasked.mjs [out-dir]
//
// Ada owns the factory, whose project Shop has a library with a how-to, its
// discussion on; scout is an agent of no project and shedder one of another
// project narrowed to it, which may not read Shop's pages. In the how-to's Comments, an @
// typed in the box offers both: scout said to answer when named, shedder said
// not to be asked here, and why. Named, shedder is said over the box not to
// be asked, with why; scout is not (that scout answers there is the API
// suite's `docasked.rs`). Nothing of the drawer lies
// over anything else, at 1280 and at a phone's 390. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { sideSettled } from './drawer.mjs';
import { side } from './sidefolds.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'docasked-data');
const home = join(out, 'docasked-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('project', 'create', '--bare', 'Shed');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'howto.md'), '# How to\n\nThe ways of selling mugs.\n');
  await cli('apply', 'std/docs', '--project', 'shop');
  await cli('page', 'discussion', 'shop-docs:howto', 'on');
  await cli('agent', 'add', 'scout', '--template', 'helper');
  await cli('agent', 'add', 'shedder', '--project', 'shed');
  await cli('agent', 'narrow', 'shedder');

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
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ── The how-to opened as a page, its Comments showing ───────────────
  await side(page, 'Pages');
  const panel = page.getByRole('navigation', { name: 'Pages', exact: true });
  const line = (id) => panel.locator(`.topic-line[data-topic="${id}"]`);
  await panel.getByRole('button', { name: 'Unfold Shop', exact: true }).click();
  await shown(line('shop-docs:howto'), 'the how-to under Shop');
  await line('shop-docs:howto').locator(':scope > .nav-row .nav-item').first().click();
  const doc = page.locator('.topic-page[data-file="docs/howto.md"]');
  await shown(doc.locator('.topic-post', { hasText: 'The ways of selling mugs.' }), 'the how-to opened as a page');
  await openPane(page, 'comments', 'its Comments in the drawer');
  const tools = page.locator('.drawer');
  const box = tools.getByLabel('Reply to the page');
  await shown(box, 'the box to say something on the how-to');

  for (const [width, height, called] of [
    [1280, 860, 'wide'],
    [390, 800, 'phone'],
  ]) {
    // The pointer off anything that opens on being pointed at (the side panel peeks out from the rail).
    await page.mouse.move(width - 4, height - 4);
    await page.setViewportSize({ width, height });
    await page.mouse.move(width - 4, height - 4);
    // At a phone's width the side panel and the rail lie over the page: folded away by its place of the rail pressed
    // again, as a person does to write.
    // At a phone's width the side panel and the rail go from over the page: what slides out is gone before anything
    // is looked at.
    await sideSettled(page);
    await shown(box, `the box at ${width}`);
    // ── An @ offers both, saying which would not be asked here ──────────
    await box.click();
    await box.pressSequentially('@s');
    const offered = page.locator('.tag-offered');
    await shown(offered.getByRole('option', { name: /@shedder/ }), 'shedder offered');
    const under = async (name) => (await offered.getByRole('option', { name: new RegExp(`@${name}`) }).locator('.asked-under').innerText()).trim();
    await page.waitForFunction(() => [...document.querySelectorAll('.tag-offered .asked-under')].some((one) => one.textContent.includes('not asked here')));
    expect(`scout said to answer when named, got ${await under('scout')}`, (await under('scout')).endsWith('answers when named'));
    expect(`shedder said not to be asked, and why, got ${await under('shedder')}`, (await under('shedder')).includes('not asked here: it may not read this page'));
    const listed = await pageCrowded(page, '.tag-offered');
    expect(`nothing of the list over anything else: ${listed.join('; ')}`, listed.length === 0);
    await page.screenshot({ path: `${out}/docasked-01-offered-${called}${looked}.png` });

    // ── Named, shedder is said over the box not to be asked ─────────────
    await offered.getByRole('option', { name: /@shedder/ }).click();
    const note = tools.locator('.tagbox-unasked');
    await shown(note, 'shedder said over the box not to be asked');
    expect(`the note to name shedder and why, got ${await note.innerText()}`, (await note.innerText()).startsWith('@shedder will not be asked: it may not read this page'));
    await box.pressSequentially(' and @scout');
    await page.keyboard.press('Escape');
    expect('scout not said over the box', !(await note.innerText()).includes('@scout'));
    const crowded = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else: ${crowded.join('; ')}`, crowded.length === 0);
    await page.screenshot({ path: `${out}/docasked-02-named-${called}${looked}.png` });
    await box.fill('');
  }

  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/docasked-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`docasked: all good; pictures in ${out}`);
