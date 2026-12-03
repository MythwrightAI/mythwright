// Words chosen in a topic's article have a bar over them, as Notion has:
// the marks, a colour of the words and of what is under them, Turn into.
//
//   DAEMON=../target/debug/factory node scripts/selectbar.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article of three
// paragraphs (Palette). Written in place, a word chosen has the bar over
// it, above it and over nothing of it, inside the window. Bold presses, and
// is then shown pressed; Blue from the text colours and Amber from the
// grounds colour two words, the blue one copied and pasted blue; Turn into,
// Heading 2 makes a paragraph a heading. Escape puts the bar away and the
// cursor stays. They save themselves as the article's Markdown says them
// (`<span data-color>`, `<mark data-bg>`, `**`, `##`), drawn in the editor
// after a reload and read so by somebody who may only read, who has no bar.
// At a phone's width the bar and its colours are inside the window. The environment
// variables are those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'selectbar-data');
const home = join(out, 'selectbar-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const PALETTE = [
  'The first paragraph has a bold word and a blue word in it.',
  '',
  'The second paragraph has an amber ground over its middle words.',
  '',
  'The third paragraph becomes a heading of its own.',
  '',
  'The fourth paragraph is chosen while it is read, and leans.',
  '',
].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const palette = JSON.parse((await cli('page', 'make', '--discussion', 'Palette', '--body', PALETTE, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', palette, '--json')).stdout).page?.data?.body ?? '';

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const DESK = { viewport: { width: 1280, height: 860 } };
  const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 };
  /** A page signed in at `to`; one that `reads` is told whoever is signed in holds no `records:write`, and has the article read. */
  const signedIn = async (to, how = DESK, reads = false) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    if (reads) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const gone = async (locator, what) => {
    await locator.waitFor({ state: 'detached', timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.topic-page');
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.topic-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };
  /**
   * Chooses `words` in what `within` finds, as the browser's selection, with the keyboard in the editor where they are in
   * one, and answers where they are on the screen.
   */
  const choose = (on, within, words) =>
    on.evaluate(
      ([within, words]) => {
        const root = document.querySelector(within);
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(words);
          if (at < 0) continue;
          text.parentElement.closest('.ProseMirror')?.focus();
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + words.length);
          const selection = document.getSelection();
          selection.removeAllRanges();
          selection.addRange(range);
          const box = range.getBoundingClientRect();
          return { top: box.top, bottom: box.bottom, left: box.left, right: box.right };
        }
        return null;
      },
      [within, words],
    );
  /** Waits for the bar over words at `words`, and holds it to being above them (or under them), over nothing of them, inside the window. */
  const barOver = async (on, words, what) => {
    const bar = on.locator('.select-bar:not([hidden])');
    await shown(bar, `the bar over ${what}`);
    // Laid a frame after the selection is made: read once it stands still beside these words, within 24px of them.
    const box = await on
      .waitForFunction(
        (words) => {
          const one = document.querySelector('.select-bar:not([hidden])')?.getBoundingClientRect();
          if (!one) return false;
          const now = `${one.top},${one.left},${one.width},${one.height}`;
          const was = window.barWas;
          window.barWas = now;
          const beside = (words.top - one.bottom >= -0.5 && words.top - one.bottom <= 24) || (one.top - words.bottom >= -0.5 && one.top - words.bottom <= 24);
          return now === was && beside ? { top: one.top, bottom: one.bottom, left: one.left, right: one.right } : false;
        },
        words,
        { timeout: 10000, polling: 'raf' },
      )
      .then((answer) => answer.jsonValue())
      .catch(async () => {
        const one = await on.evaluate(() => document.querySelector('.select-bar:not([hidden])')?.getBoundingClientRect().toJSON());
        throw new Error(`expected the bar over ${what} beside the words and not over them: bar ${JSON.stringify(one)}, words ${JSON.stringify(words)}`);
      });
    expect(`the bar over ${what} not over the words: bar ${JSON.stringify(box)}, words ${JSON.stringify(words)}`, box.bottom <= words.top + 0.5 || box.top >= words.bottom - 0.5);
    const width = await on.evaluate(() => window.innerWidth);
    expect(`the bar over ${what} inside the window across: ${JSON.stringify(box)} of ${width}`, box.left >= 0 && box.right <= width);
    return box;
  };
  const at = (title) => `${url}/topic/${encodeURIComponent(title)}`;

  const page = await signedIn(at('Palette'));
  const article = page.locator(`.topic-page[data-topic="${palette}"]`);
  const head = article.locator('.topic-page-head');
  const writer = article.locator('.topic-post .ProseMirror');
  const bar = page.locator('.select-bar:not([hidden])');
  const savedHere = (on) => on.waitForFunction(() => document.querySelector('.topic-page-head .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });

  // ── Written in place: a word chosen has the bar above it ────────────────
  await shown(writer.locator('p', { hasText: 'The first paragraph' }), 'the article, written in place');
  const bold = await choose(page, '.topic-post .ProseMirror', 'bold word');
  const first = await barOver(page, bold, 'a word chosen in the editor');
  // Above them where there is room under the head held at the top while it is written (its tools), and under them where not.
  const heldBottom = await page.evaluate(() => document.querySelector('[data-holds-top]')?.getBoundingClientRect().bottom ?? 0);
  const roomAbove = bold.top - (first.bottom - first.top) - 6 >= heldBottom + 2;
  expect(
    `the bar above the words where there is room under the head, and under them where not, got ${JSON.stringify(first)} by ${JSON.stringify(bold)}, the head to ${heldBottom}`,
    roomAbove ? first.bottom <= bold.top + 0.5 : first.top >= bold.bottom - 0.5 && first.top >= heldBottom,
  );
  for (const name of ['Bold', 'Italic', 'Underline', 'Strikethrough', 'Code', 'Link', 'Text colour', 'Background colour', 'Turn into']) {
    expect(`${name} on the bar`, (await bar.getByRole('button', { name, exact: true }).count()) === 1);
  }
  expect('Comment on the bar over words of an article, which takes comments on its words (wordcomments.mjs)', await bar.getByRole('button', { name: 'Comment', exact: true }).isVisible());
  await laid(page, 'with the bar over a word');
  await page.screenshot({ path: `${out}/selectbar-01-bar${looked}.png` });

  await bar.getByRole('button', { name: 'Bold', exact: true }).click();
  await shown(writer.locator('strong', { hasText: 'bold word' }), 'the word bold once Bold is pressed');
  await shown(bar.locator('button[aria-label="Bold"][aria-pressed="true"]'), 'Bold shown pressed over bold words');

  const blue = await choose(page, '.topic-post .ProseMirror', 'blue word');
  await barOver(page, blue, 'the blue word');
  await shown(bar.locator('button[aria-label="Bold"][aria-pressed="false"]'), 'Bold not pressed over words that are not bold');
  await bar.getByRole('button', { name: 'Text colour', exact: true }).click();
  const colours = page.getByRole('menu', { name: 'Text colour' });
  await shown(colours.getByRole('menuitemradio', { name: 'Blue' }), 'the palette offered');
  expect('Default first, then the palette', (await colours.getByRole('menuitemradio').evaluateAll((all) => all.map((one) => one.textContent.trim()))).join(',') === 'ADefault,AGrey,AAmber,AGreen,ABlue,ARed,APurple,ARose,AOlive');
  await page.screenshot({ path: `${out}/selectbar-02-colours${looked}.png` });
  await colours.getByRole('menuitemradio', { name: 'Blue' }).click();
  await shown(writer.locator('span.ink[data-color="blue"]', { hasText: 'blue word' }), 'the word blue in the editor');
  const drawnBlue = await writer.locator('span.ink[data-color="blue"]').evaluate((one) => [getComputedStyle(one).color, getComputedStyle(one.parentElement).color]);
  expect(`blue drawn in a colour of its own, got ${drawnBlue.join(' against ')}`, drawnBlue[0] !== drawnBlue[1]);

  // Copied and pasted in the editor, the colour goes with the words.
  // Each key pressed once the editor has the selection the page made: the bar over the words, and then none over the caret.
  await barOver(page, await choose(page, '.topic-post .ProseMirror', 'blue word'), 'the blue word to be copied');
  await page.keyboard.press('Control+c');
  await page.evaluate(() => {
    const last = [...document.querySelectorAll('.topic-post .ProseMirror p')].at(-1);
    const range = document.createRange();
    range.selectNodeContents(last);
    range.collapse(false);
    document.getSelection().removeAllRanges();
    document.getSelection().addRange(range);
  });
  await gone(page.locator('.select-bar:not([hidden])'), 'no bar over the caret');
  await page.keyboard.press('Control+v');
  await page.waitForFunction(() => document.querySelectorAll('.topic-post .ProseMirror span.ink[data-color="blue"]').length === 2, null, { timeout: 10000 }).catch(() => {
    throw new Error('expected the blue word pasted blue');
  });
  await page.keyboard.press('Control+z');
  await page.waitForFunction(() => document.querySelectorAll('.topic-post .ProseMirror span.ink[data-color="blue"]').length === 1, null, { timeout: 10000 });

  const amber = await choose(page, '.topic-post .ProseMirror', 'amber ground');
  await barOver(page, amber, 'the amber words');
  await bar.getByRole('button', { name: 'Background colour', exact: true }).click();
  await page.getByRole('menu', { name: 'Background colour' }).getByRole('menuitemradio', { name: 'Amber' }).click();
  await shown(writer.locator('mark.ink-ground[data-bg="amber"]', { hasText: 'amber ground' }), 'the words on amber in the editor');

  const third = await choose(page, '.topic-post .ProseMirror', 'becomes a heading');
  await barOver(page, third, 'words of the third paragraph');
  await bar.getByRole('button', { name: 'Turn into', exact: true }).click();
  await page.getByRole('menu', { name: 'Turn into' }).getByRole('menuitemradio', { name: 'Heading 2' }).click();
  await shown(writer.locator('h2', { hasText: 'The third paragraph becomes a heading of its own.' }), 'the paragraph a heading 2');

  // Escape puts the bar away, and writing is left as it was.
  const again = await choose(page, '.topic-post .ProseMirror', 'first paragraph');
  await barOver(page, again, 'words chosen again');
  await page.keyboard.press('Escape');
  await gone(page.locator('.select-bar:not([hidden])'), 'the bar put away by Escape');
  expect('the article still written and the cursor in it once the bar is put away, with nothing asked', (await writer.count()) === 1 && (await page.evaluate(() => Boolean(document.activeElement?.closest('.topic-post .ProseMirror')))) && (await page.locator('.modal').count()) === 0);
  await page.screenshot({ path: `${out}/selectbar-03-written${looked}.png` });

  // ── Saved by itself, and drawn when written and read ────────────────────
  await savedHere(page);
  const body = await bodyNow();
  for (const said of ['**bold word**', '<span data-color="blue">blue word</span>', '<mark data-bg="amber">amber ground</mark>', '## The third paragraph becomes a heading of its own.']) {
    expect(`the article to keep ${said}, got ${JSON.stringify(body)}`, body.includes(said));
  }
  const drawnIn = async (where, heading, what) => {
    await shown(where.locator('strong', { hasText: 'bold word' }), `the bold word ${what}`);
    await shown(where.locator('span.ink[data-color="blue"]', { hasText: 'blue word' }), `the blue word ${what}`);
    await shown(where.locator('mark.ink-ground[data-bg="amber"]', { hasText: 'amber ground' }), `the amber ground ${what}`);
    await shown(where.locator(heading, { hasText: 'The third paragraph becomes a heading of its own.' }), `the heading ${what}`);
  };
  await page.reload();
  await drawnIn(writer, 'h2', 'written, after a reload');
  await laid(page, 'as the coloured article is written');
  const reader = await signedIn(at('Palette'), DESK, true);
  const read = reader.locator(`.topic-page[data-topic="${palette}"] .topic-post .topic-doc-read`);
  await drawnIn(read, '.prose-heading.level-2', 'read by somebody who may only read');
  await laid(reader, 'as the coloured article is read');
  await reader.screenshot({ path: `${out}/selectbar-04-read${looked}.png` });
  expect('no bar over words chosen to whoever may only read', await (async () => {
    await choose(reader, '.topic-post .topic-doc-read', 'leans');
    // Two frames after the words are chosen, when a bar would be drawn over them.
    await reader.evaluate(() => new Promise((then) => requestAnimationFrame(() => requestAnimationFrame(then))));
    return (await reader.locator('.select-bar:not([hidden])').count()) === 0;
  })());

  // ── A phone ─────────────────────────────────────────────────────────────
  const phone = await signedIn(at('Palette'), PHONE);
  const small = phone.locator(`.topic-page[data-topic="${palette}"]`);
  await shown(small.locator('.topic-post .ProseMirror'), 'the article written in place on a phone');
  const onPhone = await choose(phone, '.topic-post .ProseMirror', 'second paragraph');
  await barOver(phone, onPhone, 'words chosen on a phone as they are written');
  await laid(phone, "with the bar at a phone's width");
  await phone.screenshot({ path: `${out}/selectbar-07-phone${looked}.png` });
  await phone.locator('.select-bar:not([hidden])').getByRole('button', { name: 'Text colour', exact: true }).tap();
  const menu = await phone.getByRole('menu', { name: 'Text colour' }).boundingBox();
  expect(`the colours inside the window on a phone, got ${JSON.stringify(menu)}`, menu.x >= 0 && menu.x + menu.width <= 390);
  await phone.screenshot({ path: `${out}/selectbar-08-phone-colours${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
