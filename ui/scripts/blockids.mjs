// A layout block chosen by its id stays the block chosen (card 1221): the
// block the Design panel will choose is outlined by its id (`id: hero`, a
// line of its own text), and stays outlined, and the same block, as a block
// is put in above it by `/`, as another block is opened as its text and
// drawn again, and as it is opened as its text itself (its text outlined
// then) and drawn again; a button inside columns too, its columns' text
// outlined while that is shown. At 1280 and at 390 wide. A position on the
// page would outline the block put in above instead, which is what the
// prototype's (card 1221, `pagebuilderproto`) did.
//
//   DAEMON=../target/debug/factory node scripts/blockids.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a layout block chosen by its id stays the block chosen (card 1221,
// `docs/pages.md`, *A block's id*): at 1280 and 390 wide, the section saying
// `id: hero` chosen by its id is outlined, and stays the one outlined (by its
// words, not its place) as a section is put in above it by `/`, as another
// block is opened as text and drawn again, and as it is opened as text itself
// (its text outlined then) and drawn again; a button inside columns, by its id,
// outlined drawn and, while the columns are shown as text, their text outlined.
// What is saved keeps each id once and names no block nobody named.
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
const data = join(out, 'blockids-data');
const home = join(out, 'blockids-home');
const shot = (name) => join(out, `blockids-${name}.png`);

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
  'Ponds hold still water.',
  '',
  '```section',
  'id: hero',
  'background: color.surface-raised',
  '## Who we are',
  'Keepers of ponds.',
  '```',
  '',
  '````columns',
  '## Fast',
  'Dug in a day.',
  '---',
  '## Deep',
  '```button',
  'id: start',
  'text: Start digging',
  'to: /dig',
  '```',
  '````',
  '',
  '```section',
  'id: foot',
  '## The end',
  '```',
  '',
].join('\n');

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Ponds');
  await cli('design', 'init', 'ponds');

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

  for (const [width, height] of [[1280, 900], [390, 844]]) {
    const title = `Ponds at ${width}`;
    const topic = JSON.parse((await cli('page', 'make', title, '--body', BODY, '--project', 'ponds', '--json')).stdout).id;
    const context = await browser.newContext({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500 });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/topic/${encodeURIComponent(title)}`);
    const editor = page.locator('.topic-post .ProseMirror');
    await editor.locator('.laid-section').first().waitFor();

    // The blocks outlined now, each whether it is drawn or its text, its id or ids, and its words: kept on the page.
    await page.evaluate(() => {
      window.__outlinedNow = () =>
        [...document.querySelectorAll('.topic-post [data-chosen]')]
          .filter((one) => one.getClientRects().length > 0 && getComputedStyle(one).outlineStyle !== 'none')
          .map((one) => ({ drawn: one.hasAttribute('data-block'), id: one.getAttribute('data-block') ?? one.getAttribute('data-block-text'), words: one.textContent ?? '' }));
    });
    /** That the one block outlined is `id`, saying `words`, drawn or shown as its text, as the page shows it. */
    const stillOutlined = async (what, id, words, drawn = true) => {
      const holds = ({ id, words, drawn }) => {
        const now = window.__outlinedNow();
        return now.length === 1 && (now[0].id ?? '').split(' ').includes(id) && now[0].words.includes(words) && now[0].drawn === drawn;
      };
      await page.waitForFunction(holds, { id, words, drawn }, { timeout: 10000 }).catch(async () => {
        const now = await page.evaluate(() => window.__outlinedNow());
        throw new Error(`expected ${what} at ${width}: block ${id} (${words}) outlined ${drawn ? 'drawn' : 'as its text'}; outlined: ${JSON.stringify(now)}`);
      });
    };
    /**
     * Edit as text on the block saying `words`, and its text shown: a section's or columns' (typed in place, card 1221 P2,
     * `write/laidview.ts`) in a box of its own, a drawn block's in the editor (`write/drawn.ts`).
     */
    const openAsText = async (words) => {
      const typed = editor.locator('.writer-laid').filter({ hasText: words });
      if (await typed.count()) {
        const host = typed.last();
        await host.hover().catch(() => {});
        await host.locator(':scope > .writer-laid-edit').click();
        await host.locator('.writer-laid-text').waitFor();
        return;
      }
      const host = editor.locator('.writer-drawn').filter({ hasText: words }).first();
      await host.hover().catch(() => {});
      await host.locator(':scope > .writer-drawn-edit').click();
      await editor.locator('.writer-drawn-head').waitFor();
    };
    const drawAgain = async () => {
      if (await editor.locator('.writer-laid-text').count()) {
        await editor.locator('.writer-laid-text').getByRole('button', { name: 'Done', exact: true }).click();
        await editor.locator('.writer-laid-text').waitFor({ state: 'detached' });
        return;
      }
      await editor.locator('.writer-drawn-head .writer-drawn-done').click();
      await editor.locator('.writer-drawn-head').waitFor({ state: 'detached' });
    };

    // ---- The hero chosen by its id, as the Design panel will choose it.
    const chose = await page.evaluate((page) => {
      const choose = window.__chooseBlock;
      if (typeof choose !== 'function') return false;
      choose(page, 'hero');
      return true;
    }, topic);
    expect(`a block to be chosen by its id at ${width}`, chose);
    await stillOutlined('the hero outlined as it is chosen', 'hero', 'Who we are');
    await page.screenshot({ path: shot(`chosen-${width}`) });

    // ---- A section put in above it by `/`: the hero is still the one outlined, not the block now where it stood.
    await editor.getByText('Ponds hold still water.').click();
    await page.keyboard.press('End');
    await page.keyboard.press('Enter');
    await page.keyboard.type('/section');
    await page.locator('.topic-post .block-menu button.chosen strong').filter({ hasText: /^Section$/ }).waitFor();
    await page.keyboard.press('Enter');
    // A block just made from the menu shows its text to be written: drawn again, there are three sections drawn.
    if (await editor.locator('.writer-drawn-head').count()) await drawAgain();
    await editor.locator('.laid-section').nth(2).waitFor();
    await stillOutlined('the hero outlined after a section is put in above it', 'hero', 'Who we are');

    // ---- Another block opened as its text and drawn again.
    await openAsText('The end');
    await stillOutlined('the hero outlined while another block is shown as its text', 'hero', 'Who we are');
    await drawAgain();
    await stillOutlined('the hero outlined after the other is drawn again', 'hero', 'Who we are');

    // ---- The hero opened as its text: its text is what is outlined, and drawn again, the hero.
    await openAsText('Who we are');
    await stillOutlined('the hero’s text outlined while it is shown as text', 'hero', 'id: hero', false);
    await page.screenshot({ path: shot(`astext-${width}`) });
    await drawAgain();
    await stillOutlined('the hero outlined again once drawn', 'hero', 'Who we are');

    // ---- A button inside columns: outlined drawn, and its columns' text outlined while that is shown.
    await page.evaluate((page) => window.__chooseBlock(page, 'start'), topic);
    await stillOutlined('the button in the columns outlined', 'start', 'Start digging');
    await openAsText('Dug in a day.');
    await stillOutlined('the columns’ text outlined while it is shown, for the button in it', 'start', 'id: start', false);
    await drawAgain();
    await stillOutlined('the button outlined again once its columns are drawn', 'start', 'Start digging');

    // ---- What was saved is the page's text with the new section and every id as it was, each once.
    await page.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 20000 });
    const body = JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data.body;
    expect(`the page saved with its ids as they were (${JSON.stringify(body)})`, ['id: hero', 'id: start', 'id: foot'].every((id) => body.split(id).length === 2) && (body.match(/```section/g) ?? []).length === 3);
    expect(`no block given an id it did not ask for (${JSON.stringify(body)})`, (body.match(/^id: /gm) ?? []).length === 3);
    await page.screenshot({ path: shot(`after-${width}`) });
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
console.log(`blockids: all good; pictures in ${out}`);
