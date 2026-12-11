// A page's branches from its Design panel (card 1221, P7; `docs/pages.md`, *Branches*): at 1280 and at 390 wide, the
// panel's Branches makes two branches of a page (Calm, then Bold from Calm), each a page beside it in no list of pages;
// Calm is put beside the page in the same view, each written in place by its own editor: a word typed into Calm is
// saved to Calm alone, and a block the panel's Blocks puts goes to the page alone (the asks named by each page's id).
// Choose… on Calm, with the others sent to the Trash, makes Calm's text and settings the page's: the page shows the
// word typed into Calm, Bold is in the Trash, and the page's History names Calm.
//
//   DAEMON=../target/debug/factory node scripts/branches.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const data = join(out, 'branches-data');
const home = join(out, 'branches-home');
const shot = (name) => join(out, `branches-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const json = async (...args) => JSON.parse((await cli(...args, '--json')).stdout);

const BODY = [
  '```section',
  'id: hero',
  '# Handmade stoneware',
  'Thrown and glazed in our studio by the river.',
  '```',
  '',
  'Open on Saturdays.',
  '',
].join('\n');

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');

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
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name) => {
    await settled(page);
    await page.screenshot({ path: shot(name) });
  };
  const waitFor = async (page, what, holds, arg, timeout = 15000) => {
    await page.waitForFunction(holds, arg, { timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  for (const [width, height] of [[1280, 900], [390, 844]]) {
    const phone = width < 500;
    const title = `Fern and Kiln at ${width}`;
    const topic = (await json('page', 'make', title, '--body', BODY, '--project', 'shop')).id;
    const context = await browser.newContext({ viewport: { width, height }, isMobile: phone, hasTouch: phone });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(`${width}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/topic/${encodeURIComponent(title)}`);
    const main = page.locator(`.view .topic-page[data-topic="${topic}"]:not([data-beside])`).first();
    await main.locator('.topic-article .laid-section').first().waitFor();

    // ---- The panel's Branches: two made, Calm from the page and Bold from Calm.
    const panel = page.getByRole('region', { name: 'Design', exact: true });
    await main.locator('.page-top').getByRole('button', { name: 'Design', exact: true }).click();
    await panel.waitFor();
    const branches = panel.locator('.design-part[data-part="Branches"]');
    await branches.scrollIntoViewIfNeeded();
    await branches.getByText('No branches yet').waitFor();
    await branches.getByLabel("The new branch's name").fill('Calm');
    await branches.getByRole('button', { name: 'Make', exact: true }).click();
    await branches.locator('.design-branch[data-branch="Calm"]').waitFor();
    await panel.getByText('Made the branch Calm').waitFor();
    await branches.getByLabel("The new branch's name").fill('Bold');
    await branches.getByLabel('Made from').selectOption({ label: 'From Calm' });
    await branches.getByRole('button', { name: 'Make', exact: true }).click();
    await branches.locator('.design-branch[data-branch="Bold"]').waitFor();
    const listed = await json('page', 'branch', topic, 'list');
    const calm = listed.branches.find((one) => one.name === 'Calm')?.id;
    const bold = listed.branches.find((one) => one.name === 'Bold')?.id;
    expect(`two branches kept, got ${JSON.stringify(listed.branches)}`, calm && bold && listed.branches.length === 2);
    const pages = JSON.stringify(await json('page', 'list'));
    expect(`no branch in the list of pages at ${width}`, !pages.includes(calm) && !pages.includes(bold));
    // The page says it has them, over its words.
    await main.locator('.branch-strip').getByRole('button', { name: 'Calm', exact: true }).waitFor();
    await picture(page, `made-${width}`);

    // ---- Calm beside the page, in the same view: two pages, each its own.
    await branches.locator('.design-branch[data-branch="Calm"]').getByRole('button', { name: 'Beside', exact: true }).click();
    const beside = page.locator(`.page-beside .topic-page[data-beside][data-topic="${calm}"]`);
    await beside.locator('.topic-article .laid-section').first().waitFor();
    await beside.locator('.branch-strip.is-branch').getByText('Calm', { exact: true }).waitFor();
    const boxes = await page.evaluate(({ topic, calm }) => {
      const box = (selector) => document.querySelector(selector)?.getBoundingClientRect();
      const one = box(`.pages-beside > .topic-page[data-topic="${topic}"]`);
      const two = box(`.page-beside .topic-page[data-topic="${calm}"]`);
      return one && two ? { one: { left: one.left, right: one.right, top: one.top, bottom: one.bottom }, two: { left: two.left, right: two.right, top: two.top } } : null;
    }, { topic, calm });
    expect(`the page and Calm drawn ${phone ? 'one over the other' : 'side by side'} at ${width}, got ${JSON.stringify(boxes)}`, boxes !== null && (phone ? boxes.two.top >= boxes.one.bottom - 1 : boxes.two.left >= boxes.one.right - 1));
    await picture(page, `beside-${width}`);

    // ---- A word typed into Calm is Calm's alone. (On a phone the panel's sheet is put away first, to reach the page.)
    if (phone) {
      await page.keyboard.press('Alt+Shift+B');
      await panel.waitFor({ state: 'detached' });
    }
    const said = beside.locator('.topic-article p').filter({ hasText: 'Open on Saturdays.' }).first();
    await said.scrollIntoViewIfNeeded();
    await said.click();
    await page.keyboard.press('End');
    await page.keyboard.type(' Calm and quiet.');
    await waitFor(page, `Calm saved at ${width}`, (calm) => document.querySelector(`.topic-page[data-topic="${calm}"] .topic-saved`)?.dataset.said === 'Saved', calm, 20000);
    const calmBody = (await json('page', 'show', calm)).page.data.body;
    expect(`Calm's text to hold the word at ${width}, got ${JSON.stringify(calmBody)}`, calmBody.includes('Open on Saturdays. Calm and quiet.'));
    const pageBody = (await json('page', 'show', topic)).page.data.body;
    expect(`the page's text not changed by Calm's at ${width}`, !pageBody.includes('Calm and quiet'));
    expect(`Calm's text otherwise the page's at ${width}`, calmBody.startsWith('```section\nid: hero\n'));
    await picture(page, `typed-${width}`);

    // ---- The panel asks the page's own editor: a block put by Blocks goes to the page, not to Calm beside it.
    if (phone) {
      await main.locator('.page-top').getByRole('button', { name: 'Design', exact: true }).click();
      await panel.waitFor();
    }
    if (!phone) {
      await page.locator('.topic-article [data-block="hero"]').first().click();
      await panel.locator('.design-part[data-part="Blocks"] .design-block-put').first().click();
      await waitFor(page, 'the page saved after the block put', (topic) => document.querySelector(`.topic-page[data-topic="${topic}"]:not([data-beside]) .topic-saved`)?.dataset.said === 'Saved', topic, 20000);
      const grew = (await json('page', 'show', topic)).page.data.body;
      expect(`the block put on the page, got ${JSON.stringify(grew)}`, grew.length > BODY.length);
      expect('the block put on the page alone, not on Calm beside it', (await json('page', 'show', calm)).page.data.body === calmBody);
    }

    // ---- Choose… Calm, the others sent to the Trash: the page says what Calm says, and its History names Calm.
    const calmLine = branches.locator('.design-branch[data-branch="Calm"]');
    await calmLine.scrollIntoViewIfNeeded();
    await calmLine.getByRole('button', { name: 'Choose…', exact: true }).click();
    const ask = calmLine.getByRole('dialog', { name: 'Choose Calm' });
    await ask.getByRole('radio', { name: 'Send the others to the Trash' }).click();
    await picture(page, `choose-${width}`);
    await ask.getByRole('button', { name: 'Choose Calm', exact: true }).click();
    await panel.getByText('Chose Calm: it is the page now, live for everyone').waitFor();
    await waitFor(page, `the page showing Calm's words at ${width}`, (topic) => document.querySelector(`.topic-page[data-topic="${topic}"]:not([data-beside]) .topic-article`)?.textContent?.includes('Calm and quiet.'), topic, 20000);
    await branches.locator('.design-branch[data-branch="Bold"]').waitFor({ state: 'detached' });
    const left = await json('page', 'branch', topic, 'list');
    expect(`Bold in the Trash and Calm kept, got ${JSON.stringify(left.branches)}`, left.branches.length === 1 && left.branches[0].id === calm);
    const read = (await json('page', 'show', topic)).page.data;
    expect(`the page's text Calm's at ${width}`, read.body === calmBody && read.title === title);
    const revisions = JSON.parse((await cli('api', 'GET', `/api/pages/${topic}/revisions`)).stdout).revisions;
    expect(`the page's last revision naming Calm, got ${JSON.stringify(revisions.at(-1)?.branch)}`, revisions.at(-1)?.branch?.name === 'Calm');
    await picture(page, `chosen-${width}`);

    // ---- The page's History says it was chosen from Calm.
    if (phone) {
      await page.keyboard.press('Alt+Shift+B');
      await panel.waitFor({ state: 'detached' });
    }
    // With the panel open its gear goes to Details; at Details, History is a tab of the drawer.
    await main.locator('.page-top .topic-drawer-open').click();
    await page.getByRole('tab', { name: /^History/ }).first().click();
    await page.locator('.topic-history-chosen').filter({ hasText: 'chosen from the branch Calm' }).first().waitFor();
    await picture(page, `history-${width}`);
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
console.log(`branches: all good; pictures in ${out}`);
