// A page's title is the end of its path, always, and renamed in place there
// (`views/pagewhere.tsx`, card 848, after card 789's title that came there
// only once scrolled past).
//
//   DAEMON=../target/debug/factory node scripts/pagecrumb.mjs [out-dir]
//
// Ada's wiki has Systems design, Foundations under it, and under that
// "Latency and throughput", and one with a title three lines long; her
// project's library has a document. On each page the path ends in its title,
// the page's one heading, and nothing over the text holds a title. Pressed,
// the title is a field in the title's own box, all of it chosen: Escape leaves
// it as it was; the keyboard taken from it by anything but her (the editor
// given it as it joins its room) keeps nothing, the field staying open with
// what she wrote and getting the keyboard back; a press elsewhere keeps
// what she wrote; and a new name typed and Enter keeps it, in the path, the
// page's tab and the daemon. Scrolled, the title stays where it is, and
// pressed it renames: the page does not go to its top. While she writes the
// composer's tools are a row of their own under the top row, beginning where
// the text begins, and stay in sight as the page scrolls. A long title is
// cut, its whole name its tip. A library's document is the same. On a phone
// it is renamed the same way; for somebody who may only read, the title is
// the path's end and nothing more. The environment variables are those of
// walkthrough.mjs.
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
const own = `pagecrumb-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const looked = `${process.env.LOOK ? '-looked' : ''}-${scheme}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const PARAGRAPH = 'How long one request takes and how many are answered in a second are two figures, and a system made better by the one is often made worse by the other.';
const LONG = Array.from({ length: 8 }, (_, at) => `## Part ${at + 1}\n\n${PARAGRAPH}\n\n${PARAGRAPH}\n\n${PARAGRAPH}`).join('\n\n');
const TITLE = 'Latency and throughput';
const LONG_TITLE = 'What is known of how long a request takes from the moment it is asked until the moment it is answered, and of everything that stands in its way between the two on a machine in use';

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Systems design', '--body', 'What it is made of.');
  await cli('page', 'make', 'Foundations', '--under', 'Systems design', '--body', 'What everything else stands on.');
  const made = async (...args) => JSON.parse((await cli('page', 'make', ...args, '--json')).stdout).id;
  const latency = await made(TITLE, '--under', 'Foundations', '--body', LONG);
  const long = await made(LONG_TITLE, '--under', 'Foundations', '--body', LONG);
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'install.md'), `# Installing\n\n${LONG}`);
  await cli('apply', 'std/docs', '--project', 'shop');
  const titleNow = async (id) => JSON.parse((await cli('page', 'show', id, '--json')).stdout).page?.data?.title;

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
  const signedIn = async (to, how, { reads = false } = {}) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    if (reads) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.topic-post :is(p, .prose-heading)').first().waitFor();
    return page;
  };
  const box = (locator) =>
    locator.evaluate((one) => {
      const { left, right, top, bottom, width, height } = one.getBoundingClientRect();
      return { left, right, top, bottom, width, height };
    });
  const near = (a, b, by = 0.6) => Math.abs(a - b) <= by;
  const path = (page) => page.locator('.topic-page .topic-top .topic-path');
  const title = (page) => path(page).locator('.topic-path-part.is-end h1.topic-page-title');
  const press = (page) => title(page).locator('button.topic-path-name');
  const field = (page) => title(page).getByLabel('Title', { exact: true });
  /** The path's end is the title, the page's one heading, and nothing over the text holds one. */
  const endsIn = async (page, words, what) => {
    await title(page).filter({ hasText: words }).waitFor();
    const headings = await page.locator('.topic-page h1').count();
    const inHead = await page.locator('.topic-page-head .topic-page-title, .topic-page-head h1').count();
    expect(`${what}: the path ending in ${words}, the page's one heading, none in its head (headings ${headings}, in the head ${inHead})`, headings === 1 && inHead === 0);
  };

  // ── A page of a wiki: the title is the path's end ───────────────────────
  const desk = await signedIn(`${url}/topic/${encodeURIComponent(latency)}`, { viewport: { width: 1280, height: 860 } });
  await endsIn(desk, TITLE, 'a page of a wiki');
  // Once its article is written in place: the editor drawn while the room is joined gives way to the one that has it.
  await desk.locator('.topic-doc-joining').waitFor({ state: 'detached' });
  expect(`the pages above it before it, got ${await path(desk).innerText()}`, (await path(desk).innerText()).replace(/\s+/g, ' ').includes('Systems design › Foundations › '));
  await desk.screenshot({ path: `${out}/pagecrumb-1-page${looked}.png` });

  // ── Renamed in place: Escape leaves it, Enter keeps it ─────────────────
  const before = await box(press(desk));
  await press(desk).click();
  await field(desk).waitFor();
  const naming = await box(desk.locator('.topic-path-sized'));
  expect(`the field in the title's own box, ${JSON.stringify({ before, naming })}`, near(naming.left, before.left) && near(naming.top, before.top) && near(naming.height, before.height) && near(naming.width, before.width, 2));
  // The field is given the keyboard and its words chosen once it is drawn (an effect after the frame), so what is
  // waited on is that, as the page shows it, and not the moment it appears.
  const chosen = await field(desk)
    .evaluate((one) => new Promise((done) => {
      const all = () => one === document.activeElement && one.selectionStart === 0 && one.selectionEnd === one.value.length;
      const until = Date.now() + 5000;
      const look = () => (all() || Date.now() > until ? done(all()) : requestAnimationFrame(look));
      look();
    }));
  expect('all of the title chosen', chosen);
  await desk.screenshot({ path: `${out}/pagecrumb-2-renaming${looked}.png`, clip: { x: 0, y: 0, width: 1280, height: 120 } });
  await field(desk).fill('Thrown away');
  await field(desk).press('Escape');
  await press(desk).filter({ hasText: TITLE }).waitFor();
  expect('Escape to leave it as it was', (await titleNow(latency)) === TITLE);
  // The keyboard taken from the field by anything but the person (the article's editor given it as it joins its room):
  // nothing is kept, the field stays open with what was written in it, and has the keyboard back.
  await press(desk).click();
  await field(desk).fill('Half written');
  await desk.evaluate(() => document.querySelector('.topic-post .ProseMirror').focus());
  await desk.waitForFunction(() => document.activeElement?.classList.contains('topic-path-field'));
  expect('the field open still, with what was written in it', (await field(desk).inputValue()) === 'Half written');
  expect(`nothing kept for the keyboard taken from it, got ${await titleNow(latency)}`, (await titleNow(latency)) === TITLE);
  await field(desk).press('Escape');
  await press(desk).filter({ hasText: TITLE }).waitFor();
  // Left by the person, by a press elsewhere, what was written is kept.
  await press(desk).click();
  await field(desk).fill('Latency and throughput, measured');
  await desk.locator('.topic-post .ProseMirror p').first().click();
  await press(desk).filter({ hasText: 'Latency and throughput, measured' }).waitFor();
  for (let asked = 0; asked < 50 && (await titleNow(latency)) !== 'Latency and throughput, measured'; asked += 1) await desk.waitForTimeout(100);
  expect(`left by a press elsewhere, the name kept, got ${await titleNow(latency)}`, (await titleNow(latency)) === 'Latency and throughput, measured');
  await press(desk).click();
  await field(desk).fill('Latency, throughput');
  await field(desk).press('Enter');
  await press(desk).filter({ hasText: 'Latency, throughput' }).waitFor();
  for (let asked = 0; asked < 50 && (await titleNow(latency)) !== 'Latency, throughput'; asked += 1) await desk.waitForTimeout(100);
  expect(`the new name kept, got ${await titleNow(latency)}`, (await titleNow(latency)) === 'Latency, throughput');
  await desk.locator('.tab', { hasText: 'Latency, throughput' }).first().waitFor();

  // ── Scrolled, it stays where it is, and pressed it renames ─────────────
  const scroller = desk.locator('.topic-page').first();
  await desk.locator('.topic-post .prose-heading, .topic-post h2', { hasText: 'Part 6' }).first().scrollIntoViewIfNeeded();
  const scrolled = await scroller.evaluate((one) => {
    let at = one;
    while (at && at.scrollHeight <= at.clientHeight) at = at.parentElement;
    return at ? at.scrollTop : 0;
  });
  expect(`the page scrolled, got ${scrolled}`, scrolled > 200);
  const still = await box(press(desk));
  expect(`the title where it was, ${JSON.stringify({ still, before })}`, near(still.top, before.top) && near(still.left, before.left));
  await press(desk).click();
  await field(desk).waitFor();
  const after = await scroller.evaluate((one) => {
    let at = one;
    while (at && at.scrollHeight <= at.clientHeight) at = at.parentElement;
    return at ? at.scrollTop : 0;
  });
  expect(`pressed, the page not taken to its top, ${scrolled} then ${after}`, near(after, scrolled, 2));
  await field(desk).press('Escape');

  // ── The tools: a row of their own, where the text begins ───────────────
  await desk.locator('.topic-post .ProseMirror p').nth(3).click();
  const tools = desk.locator('.topic-page-head.is-writing .topic-editing-tools');
  await tools.waitFor();
  const [row, toolsBox, text] = [await box(desk.locator('.topic-top')), await box(tools), await box(desk.locator('.topic-post .ProseMirror'))];
  expect(`the tools under the top row, in sight, ${JSON.stringify({ row, toolsBox })}`, toolsBox.top >= row.bottom - 0.5 && toolsBox.top <= row.bottom + 40);
  expect(`the tools beginning where the text begins, ${JSON.stringify({ toolsBox, text })}`, Math.abs(toolsBox.left - text.left) <= 24);
  expect('no title in the row of tools', (await desk.locator('.topic-page-head .topic-page-title').count()) === 0);
  await desk.screenshot({ path: `${out}/pagecrumb-3-writing${looked}.png` });

  // ── A long title is cut, its whole name its tip ────────────────────────
  await desk.goto(`${url}/topic/${encodeURIComponent(long)}`);
  await endsIn(desk, LONG_TITLE.slice(0, 20), 'a page with a long title');
  const cut = await press(desk).evaluate((one) => ({ cut: one.scrollWidth > one.clientWidth, tip: one.title, row: one.closest('.topic-top').getBoundingClientRect().height }));
  expect(`a long title cut on one line, its whole name its tip, ${JSON.stringify(cut)}`, cut.cut && cut.tip.startsWith(LONG_TITLE) && cut.row < 60);

  // ── A library's document: the same ────────────────────────────────────
  await desk.goto(`${url}/shop/repo/docs/install.md`);
  await endsIn(desk, 'Installing', "a library's document");
  expect(`its library before it, got ${await path(desk).innerText()}`, /Docs\s*›\s*Installing/i.test((await path(desk).innerText()).replace(/\s+/g, ' ')));
  await desk.screenshot({ path: `${out}/pagecrumb-4-document${looked}.png` });

  // ── On a phone, renamed the same way ───────────────────────────────────
  const phone = await signedIn(`${url}/topic/${encodeURIComponent(latency)}`, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await endsIn(phone, 'Latency, throughput', 'on a phone');
  const pathBox = await box(path(phone));
  expect(`the path inside the screen, ${JSON.stringify(pathBox)}`, pathBox.left >= 0 && pathBox.right <= 390);
  await press(phone).tap();
  await field(phone).fill(TITLE);
  await field(phone).press('Enter');
  await press(phone).filter({ hasText: TITLE }).waitFor();
  await phone.screenshot({ path: `${out}/pagecrumb-5-phone${looked}.png` });

  // ── For somebody who may only read ──────────────────────────────────────
  const reader = await signedIn(`${url}/topic/${encodeURIComponent(latency)}`, { viewport: { width: 1280, height: 860 } }, { reads: true });
  await endsIn(reader, TITLE, 'for a reader');
  expect('nothing to press to rename it', (await press(reader).count()) === 0 && (await reader.locator('.topic-page-head').evaluate((one) => getComputedStyle(one).display)) === 'none');

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/pagecrumb-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
