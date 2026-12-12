// Blocks moved into and out of sections and columns by their grip (card
// 1221, the page builder; `docs/pages.md`, *Laying a page out*): at 1280, a
// paragraph of the page carried by its grip into a section (the section
// outlined and the line inside it while it is carried), let go there and kept
// so in the page's text; Ctrl and Z puts it back; a block of the section carried
// out of it to the page's foot; a column's block carried into the next column;
// and by the keyboard, Ctrl and / then Move down taking a paragraph into the
// section and Move up out of it again. At 390, by touch, a block of the section
// moved out of it by its grip's menu (Move up), and back in (Move down). Each
// step is read back with `mw page show`: the text is what was done and no more.
//
//   DAEMON=../target/debug/factory node scripts/laidmoved.mjs [out-dir]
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
const data = join(out, 'laidmoved-data');
const home = join(out, 'laidmoved-home');
const shot = (name) => join(out, `laidmoved-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 26 });

const BODY = ['Intro words.', '', '```section', '# In the section', 'Its words.', '```', '', 'Outside words.', '', '````columns', '## Left', 'Left words.', '---', '## Right', 'Right words.', '````', ''].join('\n');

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
  const bodyOf = async (topic) => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data.body;
  /** The page's text, read until it is `wanted` (each page saves what it changed by itself, a moment after). */
  const kept = async (topic, wanted, what) => {
    let said = '';
    for (let asked = 0; asked < 100; asked += 1) {
      said = await bodyOf(topic);
      if (said === wanted) return;
      await new Promise((done) => setTimeout(done, 150));
    }
    throw new Error(`expected the text ${what}, got ${JSON.stringify(said)}`);
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name) => {
    await settled(page);
    await page.screenshot({ path: shot(name) });
  };

  for (const [width, height] of [[1280, 900], [390, 844]]) {
    const title = `Moving at ${width}`;
    const topic = JSON.parse((await cli('page', 'make', title, '--body', BODY, '--project', 'shop', '--json')).stdout).id;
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
    await page.goto(`${url}/topic/${encodeURIComponent(title)}`);
    const editor = page.locator('.topic-post .ProseMirror').first();
    await editor.locator('.writer-laid .laid-section h1').getByText('In the section').waitFor();
    const grip = page.locator('.block-handle').getByRole('button', { name: 'Drag to move, or open the menu' });
    const menu = page.getByRole('menu', { name: 'Block' });
    /** The paragraph or heading saying `words`, wherever it stands. */
    const block = (words) => editor.locator('p, h1, h2', { hasText: new RegExp(`^${words}$`) }).first();
    /** Points at the block saying `words` until the handle stands beside it. */
    const pointAt = async (words) => {
      const at = await block(words).boundingBox();
      await page.mouse.move(at.x + 12, at.y + Math.min(at.height / 2, 10));
      await page
        .waitForFunction(
          (words) => {
            const handle = document.querySelector('.block-handle');
            const one = [...document.querySelectorAll('.topic-post .ProseMirror :is(p, h1, h2)')].find((node) => node.textContent === words);
            if (handle?.dataset.shown !== 'true' || !one) return false;
            const [a, b] = [handle.getBoundingClientRect(), one.getBoundingClientRect()];
            return a.top + a.height / 2 >= b.top - 2 && a.top + a.height / 2 <= b.bottom + 2 && a.right <= b.left + 1;
          },
          words,
          { timeout: 8000 },
        )
        .catch(() => {
          throw new Error(`expected the grip beside “${words}” at ${width}`);
        });
    };
    /** Carries the block saying `words` by its grip to (`x`, `y`), checks what is shown on the way (`seen`), and lets it go. */
    const carry = async (words, to, seen) => {
      await pointAt(words);
      const g = await grip.boundingBox();
      await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2);
      await page.mouse.down();
      await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2 + 6);
      await page.mouse.move(to.x, to.y, { steps: 8 });
      const shown = await page.evaluate(() => {
        const box = (one) => (one && !one.hidden ? one.getBoundingClientRect().toJSON() : null);
        return { line: box(document.querySelector('.block-drop')), into: box(document.querySelector('.block-drop-into')) };
      });
      await seen?.(shown);
      await page.mouse.up();
    };
    /** The box of what holds `words`: its section's inside or its column. */
    const holderOf = (words) => block(words).evaluate((one) => one.closest('.laid-section-inner, .laid-column, .laid-card').getBoundingClientRect().toJSON());

    if (!touch) {
      // ---- "Outside words." carried into the section, between its heading and its words: the section outlined and the line in it.
      const heading = await block('In the section').boundingBox();
      const section = await holderOf('Its words.');
      await carry('Outside words.', { x: heading.x + 40, y: heading.y + heading.height + 2 }, async ({ line, into }) => {
        expect(`the section outlined while the block would go into it at ${width}, got ${JSON.stringify(into)} for ${JSON.stringify(section)}`, into !== null && Math.abs(into.left - section.left) < 2 && Math.abs(into.top - section.top) < 2 && Math.abs(into.width - section.width) < 2);
        expect(`the line inside the section at ${width}, got ${JSON.stringify(line)}`, line !== null && line.left >= section.left - 1 && line.right <= section.right + 1 && line.top > heading.y && line.top < heading.y + heading.height + 20);
        await picture(page, `carrying-into-${width}`);
      });
      const intoSection = BODY.replace('Outside words.\n\n', '').replace('# In the section\nIts words.', '# In the section\n\nOutside words.\n\nIts words.');
      await kept(topic, intoSection, `with “Outside words.” in the section at ${width}`);
      expect('the block drawn in the section', (await block('Outside words.').evaluate((one) => Boolean(one.closest('.laid-section')))) === true);
      await picture(page, `into-${width}`);

      // ---- Ctrl and Z puts it back where it was.
      await block('Intro words.').click();
      await page.keyboard.press('Control+z');
      await kept(topic, BODY, `as it was after Ctrl and Z at ${width}`);
      expect('the block drawn out of the section again', (await block('Outside words.').evaluate((one) => one.closest('.laid-section') === null)) === true);

      // ---- "Its words." carried out of the section, to the page's foot.
      const last = await editor.locator(':scope > *').last().boundingBox();
      await carry('Its words.', { x: last.x + 40, y: last.y + last.height + 4 }, async ({ line, into }) => {
        expect(`nothing outlined as the block would go to the page's foot at ${width}, got ${JSON.stringify(into)}`, into === null);
        expect(`the line under the columns at ${width}`, line !== null && line.top >= last.y + last.height - 4);
      });
      const outOfSection = BODY.replace('# In the section\nIts words.', '# In the section').replace(/````\n$/, '````\n\nIts words.\n');
      await kept(topic, outOfSection, `with “Its words.” at the page's foot at ${width}`);
      await page.keyboard.press('Control+z');
      await kept(topic, BODY, `as it was after Ctrl and Z again at ${width}`);

      // ---- "Left words." carried from the left column into the right one, under its heading.
      const right = await block('Right').boundingBox();
      const column = await holderOf('Right words.');
      await carry('Left words.', { x: right.x + 30, y: right.y + right.height + 2 }, async ({ into }) => {
        expect(`the right column outlined at ${width}, got ${JSON.stringify(into)} for ${JSON.stringify(column)}`, into !== null && Math.abs(into.left - column.left) < 2 && Math.abs(into.width - column.width) < 2);
      });
      const nextColumn = BODY.replace('## Left\nLeft words.', '## Left').replace('## Right\nRight words.', '## Right\n\nLeft words.\n\nRight words.');
      await kept(topic, nextColumn, `with “Left words.” in the right column at ${width}`);
      await picture(page, `column-${width}`);
      await page.keyboard.press('Control+z');
      await kept(topic, BODY, `as it was after Ctrl and Z a third time at ${width}`);

      // ---- The keyboard: Ctrl and /, then Move down, takes "Intro words." into the section; Move up takes it out again.
      await block('Intro words.').click();
      await page.keyboard.press('Control+/');
      await menu.waitFor();
      await menu.getByRole('menuitem', { name: 'Move down' }).focus();
      await page.keyboard.press('Enter');
      const introIn = BODY.replace('Intro words.\n\n```section\n# In the section', '```section\nIntro words.\n\n# In the section');
      await kept(topic, introIn, `with “Intro words.” first in the section by the keyboard at ${width}`);
      await block('Intro words.').click();
      await page.keyboard.press('Control+/');
      await menu.waitFor();
      await menu.getByRole('menuitem', { name: 'Move up' }).focus();
      await page.keyboard.press('Enter');
      await kept(topic, BODY, `with “Intro words.” out of the section again by the keyboard at ${width}`);
    } else {
      // ---- By touch: the grip is of the block the cursor is in; its menu's Move up takes "In the section" out of the section.
      await block('In the section').tap();
      await page.waitForFunction(() => document.querySelector('.block-handle')?.dataset.shown === 'true');
      const handleAt = await page.locator('.block-handle').boundingBox();
      const heading = await block('In the section').boundingBox();
      expect(`the grip beside the section's heading at ${width}, got ${JSON.stringify(handleAt)} for ${JSON.stringify(heading)}`, Math.abs(handleAt.y + handleAt.height / 2 - (heading.y + heading.height / 2)) < heading.height && handleAt.x + handleAt.width <= heading.x + 1 && handleAt.x >= 0);
      await grip.tap();
      await menu.waitFor();
      await picture(page, `menu-${width}`);
      await menu.getByRole('menuitem', { name: 'Move up' }).tap();
      const out = BODY.replace('```section\n# In the section\n', '# In the section\n\n```section\n');
      await kept(topic, out, `with the heading out of the section by touch at ${width}`);
      expect('the heading drawn out of the section', (await block('In the section').evaluate((one) => one.closest('.laid-section') === null)) === true);
      await picture(page, `out-${width}`);
      // Its menu's Move down takes it back in.
      await block('In the section').tap();
      await grip.tap();
      await menu.waitFor();
      await menu.getByRole('menuitem', { name: 'Move down' }).tap();
      await kept(topic, BODY, `with the heading back in the section by touch at ${width}`);
    }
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
console.log(`laidmoved: all good; pictures in ${out}`);
