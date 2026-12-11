// A section's and a column's words typed in place (card 1221, the page
// builder's P2; `docs/pages.md`, *Laying a page out*): at 1280 and at 390
// wide, a page holding a section, columns (one with a button in it) and cards
// opens with their words as words of the editor, not as code, and their keys
// out of sight; a word typed in the section and one in a column are saved,
// and read back with `mw page show` the page's text is the text it was with
// those two words alone changed, every fence, key and line between columns
// as written; read again it shows them where they were typed. Edit as text
// shows a block's text, its keys first, and Cancel puts it away changing
// nothing. At 1280, Ada and Grace type in one column at once, each in a
// window of her own, and both words are kept, on both pages and in the text.
//
// It also measures how long a long page (200 blocks, half of them layout
// blocks) takes to open in the editor, and prints it (`LONG_RUNS`, 3).
//
//   DAEMON=../target/debug/factory node scripts/typedinplace.mjs [out-dir]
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
const data = join(out, 'typedinplace-data');
const home = join(out, 'typedinplace-home');
const hers = join(out, 'typedinplace-grace');
const shot = (name) => join(out, `typedinplace-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
// Homes of their own, so that nothing here reads or writes what a factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home), maxBuffer: 1 << 26 });
const grace = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

const BODY = [
  'Notes from the studio.',
  '',
  '```section',
  'id: hero',
  'background: color.surface-raised',
  '# Handmade stoneware',
  'Thrown and glazed in our studio by the river.',
  '```',
  '',
  '````columns',
  '### Made by hand',
  'Every piece is thrown on the wheel.',
  '---',
  '### Glazes we mix',
  'Lead-free and food safe.',
  '```button',
  'text: Order',
  'to: /shop',
  '```',
  '````',
  '',
  '````cards',
  '### Mugs',
  '---',
  '### Bowls',
  '````',
  '',
].join('\n');

/** The text once the two words are typed: in the section's paragraph, and at the end of the second column's words. */
const TYPED = BODY.replace('by the river.', 'by the river. Fired twice.').replace('Lead-free and food safe.', 'Lead-free and food safe. Tested yearly.');

/** A long page: 200 blocks, half of them layout blocks (sections, columns and cards), the rest headings and paragraphs. */
function longPage() {
  const blocks = [];
  for (let n = 0; n < 50; n += 1) {
    blocks.push(`## Part ${n}`, `Words of part ${n}, a line of them with *marks* and a [link](https://example.com/${n}).`);
    if (n % 2 === 0) blocks.push(`\`\`\`section\nbackground: color.surface-raised\n### Band ${n}\nA band of words, ${n}.\n\`\`\``);
    else blocks.push(`\`\`\`\`columns\n### Left ${n}\n- one\n- two\n---\n### Right ${n}\nWords on the right.\n\`\`\`\``);
    blocks.push(n % 3 === 0 ? `\`\`\`cards\n### One ${n}\n---\n### Two ${n}\n---\n### Three ${n}\n\`\`\`` : `\`\`\`section\n### Note ${n}\nA note.\n\`\`\``);
  }
  return `${blocks.join('\n\n')}\n`;
}

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'grace@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await grace('register', '--email', 'grace@example.com', '--name', 'Grace', '--password', 'correct horse', '--invite', code);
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
  const signedIn = async (who, width, height) => {
    const context = await browser.newContext({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500 });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${who}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(`${who}@example.com`);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return { context, page };
  };
  const waitFor = async (page, what, holds, arg, timeout = 15000) => {
    await page.waitForFunction(holds, arg, { timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name) => {
    await settled(page);
    await page.screenshot({ path: shot(name) });
  };
  /** Puts the cursor at the end of the block of the editor saying `words`, the keyboard in the editor. */
  const put = (page, words) =>
    page.evaluate((words) => {
      const root = document.querySelector('.topic-post .ProseMirror');
      root.focus();
      const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
      for (let text = walk.nextNode(); text; text = walk.nextNode()) {
        if (!text.textContent.includes(words)) continue;
        const range = document.createRange();
        range.selectNodeContents(text.parentElement.closest('p, h1, h2, h3, li'));
        range.collapse(false);
        const chosen = window.getSelection();
        chosen.removeAllRanges();
        chosen.addRange(range);
        return true;
      }
      throw new Error(`no “${words}” in the editor`);
    }, words);
  const saved = (page, what) => waitFor(page, `the page saved ${what}`, () => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', undefined, 20000);
  const bodyOf = async (topic) => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data.body;
  const editorOf = (page) => page.locator('.topic-post .ProseMirror').first();

  // ---- A long page opened in the editor: how long until its every block is drawn (printed, before anything is checked).
  const long = longPage();
  const longTopic = JSON.parse((await cli('page', 'make', 'A long page', '--body', long, '--project', 'shop', '--json')).stdout).id;
  {
    const { context, page } = await signedIn('ada', 1280, 900);
    const took = [];
    for (let n = 0; n < Number(process.env.LONG_RUNS ?? 3); n += 1) {
      await page.goto(`${url}/topic/${encodeURIComponent('A long page')}`);
      const began = await page.evaluate(() => performance.now());
      // Every block drawn: the last block's words in sight at the editor's foot, drawn or typed in place.
      await page.waitForFunction(() => {
        const root = document.querySelector('.topic-post .ProseMirror');
        let last = root?.lastElementChild ?? null;
        while (last && last.getClientRects().length === 0) last = last.previousElementSibling;
        return root !== null && root.childElementCount >= 200 && (last?.textContent ?? '').includes('Note 49');
      }, null, { timeout: 60000, polling: 'raf' });
      const ended = await page.evaluate(() => performance.now());
      took.push(Math.round(ended - began));
    }
    const sorted = [...took].sort((a, b) => a - b);
    console.log(`typedinplace: a page of 200 blocks (${long.length} characters) opened in the editor in ${took.join(', ')} ms (median ${sorted[Math.floor(sorted.length / 2)]} ms)`);
    expect('the long page written back as it was', (await bodyOf(longTopic)) === long);
    await context.close();
  }

  for (const [width, height] of [[1280, 900], [390, 844]]) {
    const title = `Fern and Kiln at ${width}`;
    const topic = JSON.parse((await cli('page', 'make', title, '--body', BODY, '--project', 'shop', '--json')).stdout).id;
    const path = `/topic/${encodeURIComponent(title)}`;
    const { context, page } = await signedIn('ada', width, height);
    lastPage = page;
    await page.goto(`${url}${path}`);
    const editor = editorOf(page);
    await editor.waitFor();

    // ---- Typed in place: the section's, the columns' and the cards' words are the editor's, their keys out of sight.
    await editor.locator('.writer-laid .laid-section h1').getByText('Handmade stoneware').waitFor();
    await editor.locator('.writer-laid .laid-columns > .laid-column p').getByText('Lead-free and food safe.').waitFor();
    await editor.locator('.writer-laid .laid-cards > .laid-card h3').getByText('Bowls').waitFor();
    const laid = await page.evaluate(() => {
      const root = document.querySelector('.topic-post .ProseMirror');
      return {
        typed: root.querySelectorAll('.writer-laid').length,
        drawn: [...root.querySelectorAll('.writer-drawn')].map((one) => one.dataset.drawn),
        words: [...root.querySelectorAll('.writer-laid')].map((one) => one.innerText).join('\n'),
        editable: root.querySelector('.laid-column p')?.isContentEditable ?? false,
        hero: root.querySelector('.writer-laid > .laid-section')?.dataset.block ?? null,
      };
    });
    expect(`three blocks typed in place at ${width}, got ${JSON.stringify(laid)}`, laid.typed === 3 && laid.editable);
    expect(`only the button drawn as a block at ${width}, got ${laid.drawn.join(', ')}`, laid.drawn.join(',') === 'button');
    expect(`no key in sight at ${width}`, !/id: hero|background:/.test(laid.words));
    expect(`the section wearing its id at ${width}`, laid.hero === 'hero');
    await picture(page, `opened-${width}`);

    // ---- A word typed in the section and one in a column: the text is the text it was with those two alone changed.
    await put(page, 'by the river.');
    await page.keyboard.type(' Fired twice.');
    await put(page, 'Lead-free and food safe.');
    await page.keyboard.type(' Tested yearly.');
    await saved(page, `after typing at ${width}`);
    await waitFor(page, 'the second word saved', () => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', undefined, 20000);
    const body = await bodyOf(topic);
    expect(`the text with only the two words changed at ${width}, got ${JSON.stringify(body)}`, body === TYPED);
    await picture(page, `typed-${width}`);

    // ---- Read again: the words where they were typed.
    await page.reload();
    await editorOf(page).locator('.writer-laid .laid-section p').getByText('Fired twice.').waitFor();
    await editorOf(page).locator('.writer-laid .laid-column p').getByText('Tested yearly.').waitFor();
    expect(`the text unchanged by opening it again at ${width}`, (await bodyOf(topic)) === TYPED);

    // ---- Edit as text: the block's text, its keys first; Cancel changes nothing.
    if (width > 500) {
      const block = editorOf(page).locator('.writer-laid').first();
      await block.hover();
      await block.locator('.writer-laid-edit').click();
      const area = block.locator('.writer-laid-area');
      await area.waitFor();
      const shown = await area.inputValue();
      expect(`the section's text in the box, its keys first, got ${JSON.stringify(shown)}`, shown === 'id: hero\nbackground: color.surface-raised\n# Handmade stoneware\nThrown and glazed in our studio by the river. Fired twice.');
      await picture(page, `astext-${width}`);
      await block.getByRole('button', { name: 'Cancel', exact: true }).click();
      await area.waitFor({ state: 'detached' });
      expect('the text unchanged by Edit as text and Cancel', (await bodyOf(topic)) === TYPED);
    }

    // ---- Two people typing in one column at once: both words kept, on both pages and in the text.
    if (width > 500) {
      const theirs = await signedIn('grace', width, height);
      await theirs.page.goto(`${url}${path}`);
      await editorOf(theirs.page).locator('.writer-laid .laid-column h3').getByText('Made by hand').waitFor();
      await put(page, 'Every piece is thrown on the wheel.');
      await put(theirs.page, 'Made by hand');
      await Promise.all([page.keyboard.type(' Ada was here.', { delay: 20 }), theirs.page.keyboard.type(' and Grace', { delay: 20 })]);
      const together = TYPED.replace('Every piece is thrown on the wheel.', 'Every piece is thrown on the wheel. Ada was here.').replace('### Made by hand', '### Made by hand and Grace');
      // The column's words, block by block, without the other's caret drawn among them.
      const words = (page) =>
        page.evaluate(() =>
          [...(document.querySelector('.topic-post .ProseMirror .laid-column')?.querySelectorAll('h3, p') ?? [])]
            .map((block) => {
              const copy = block.cloneNode(true);
              for (const caret of copy.querySelectorAll('.live-caret')) caret.remove();
              return copy.textContent;
            })
            .join('\n'),
        );
      let said = [];
      for (let asked = 0; asked < 100; asked += 1) {
        said = [await words(page), await words(theirs.page)];
        if (said[0] === said[1] && said[0].includes('Ada was here.') && said[0].includes('Made by hand and Grace')) break;
        await page.waitForTimeout(200);
      }
      expect(`both pages showing both words in the column, got ${JSON.stringify(said)}`, said[0] === said[1] && said[0].includes('Ada was here.') && said[0].includes('Made by hand and Grace'));
      await saved(page, 'after both typed');
      let kept = '';
      // Each page saves what it typed: the text is read until both are in it.
      for (let asked = 0; asked < 100 && kept !== together; asked += 1) {
        kept = await bodyOf(topic);
        if (kept !== together) await page.waitForTimeout(200);
      }
      expect(`the text holding both words and nothing else changed, got ${JSON.stringify(kept)}`, kept === together);
      await picture(page, `together-ada-${width}`);
      await picture(theirs.page, `together-grace-${width}`);
      await theirs.context.close();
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
console.log(`typedinplace: all good; pictures in ${out}`);
