// A topic's page is written in place, as Notion's are, and saves itself.
//
//   DAEMON=../target/debug/factory node scripts/liveedit.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article of three
// paragraphs (Live). Opened, it is the editor already: no Edit, Done,
// Cancel or Editing, and no outline round it. With the keyboard in it the
// head stays in sight, with no row of tools under it. Typed in, the head says
// Saving… and then Saved, and the daemon keeps it with nobody pressing
// anything; typed again in the same sitting it is still one revision, and
// after the page is left (hidden) another. Ctrl and S saves at once and
// the browser's own save is kept from happening. A change made from a
// terminal while nothing is typed comes into the editor where it is, the
// editor the same element; one made while something typed is on its way is
// put together with it, both kept; and one to the same lines writes nothing
// of either, and the page asks which each such place says, and saves that. Bold from the bar over words chosen
// changes those words and nothing else is drawn anew (the article is the same
// element before and after, and after it is saved); words chosen across two
// paragraphs have the bar, and Italic leans both. At a phone's width the
// head and the article lie over nothing. The environment variables are
// those of walkthrough.mjs (`SCHEME`, `LOOK` among them).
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
const data = join(out, 'liveedit-data');
const home = join(out, 'liveedit-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const LIVE = ['The first paragraph, which is chosen and made bold.', '', 'The second paragraph, which somebody else changes.', '', 'The third paragraph, which is typed after.', ''].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const live = JSON.parse((await cli('page', 'make', '--discussion', 'Live', '--body', LIVE, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', live, '--json')).stdout).page?.data?.body ?? '';
  const elsewhere = (body) => cli('record', 'set', live, `body=${body}`);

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
  const signedIn = async (to, how = DESK) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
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
  /** Waits until the daemon keeps a body that `holds` says is the one: asked of it, a fifth of a second apart, for fifteen seconds at most. */
  const kept = async (_on, holds, what) => {
    const test = new Function('body', `return ${holds}`);
    let body = '';
    for (let asked = 0; asked < 75; asked += 1) {
      body = await bodyNow();
      if (test(body)) return;
      await new Promise((then) => setTimeout(then, 200));
    }
    throw new Error(`expected the daemon to keep ${what}, got ${JSON.stringify(body)}`);
  };
  // Read with a key of Ada's, from here.
  const { token } = JSON.parse((await cli('key', 'revisions', '--json')).stdout);
  const revisions = async () => {
    const read = await (await fetch(`${url}/api/pages/${encodeURIComponent(live)}/revisions`, { headers: { authorization: `Bearer ${token}` } })).json();
    if (!Array.isArray(read.revisions)) throw new Error(`expected the revisions read, got ${JSON.stringify(read)}`);
    return read.revisions.map((one) => one.body);
  };
  /** Chooses `words` (and through `to`, where it is another paragraph's) in the editor, as the browser's selection. */
  const choose = (on, words, to = null) =>
    on.evaluate(
      ([words, to]) => {
        const root = document.querySelector('.topic-post .ProseMirror');
        const find = (said) => {
          const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
          for (let text = walk.nextNode(); text; text = walk.nextNode()) {
            const at = text.textContent.indexOf(said);
            if (at >= 0) return [text, at];
          }
          throw new Error(`no ${said}`);
        };
        root.focus();
        const [from, at] = find(words);
        const range = document.createRange();
        range.setStart(from, at);
        if (to) {
          const [end, there] = find(to);
          range.setEnd(end, there + to.length);
        } else range.setEnd(from, at + words.length);
        document.getSelection().removeAllRanges();
        document.getSelection().addRange(range);
      },
      [words, to],
    );
  /** Puts the cursor at the end of the paragraph saying `words`. */
  const after = (on, words) =>
    on.evaluate((words) => {
      const root = document.querySelector('.topic-post .ProseMirror');
      const paragraph = [...root.querySelectorAll('p')].find((one) => one.textContent.includes(words));
      root.focus();
      const range = document.createRange();
      range.selectNodeContents(paragraph);
      range.collapse(false);
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
    }, words);
  const at = (title) => `${url}/topic/${encodeURIComponent(title)}`;

  const page = await signedIn(at('Live'));
  const article = page.locator(`.topic-page[data-topic="${live}"]`);
  const head = article.locator('.topic-top');
  const writer = article.locator('.topic-post .ProseMirror');
  const saved = article.locator('.topic-top .topic-saved');
  const savedSays = (word, what) =>
    // How saving stands is what the mark stands for, and no words on the page (card 844).
    page.waitForFunction((word) => document.querySelector('.topic-top .topic-saved')?.dataset.said === word, word, { timeout: 15000 }).then(
      async () => expect(`no words of saving ${what}`, ((await saved.textContent()) ?? '') === ''),
      async () => {
        throw new Error(`expected the mark to stand for ${word} ${what}, got ${JSON.stringify(await saved.getAttribute('data-said'))}`);
      },
    );

  // ── Written in place, from the first ──────────────────────────────────
  await shown(writer.locator('p', { hasText: 'The first paragraph' }), 'the article as the editor, as it is opened');
  for (const [what, gone] of [
    ['no Edit', head.locator('button.topic-edit')],
    ['no Done', head.getByRole('button', { name: 'Done', exact: true })],
    ['no Cancel', page.getByRole('button', { name: 'Cancel', exact: true })],
    ['no Editing', page.locator('.topic-editing-mark')],
    ['no Save', page.getByRole('button', { name: 'Save', exact: true })],
  ]) {
    expect(what, (await gone.count()) === 0);
  }
  expect('no outline round the article', (await article.locator('.topic-post .topic-doc').evaluate((one) => getComputedStyle(one).boxShadow)) === 'none');
  expect('nothing said of saving before anything is typed', ((await saved.textContent()) ?? '') === '');
  // The article element, which nothing is to draw anew from here.
  await writer.evaluate((one) => (window.liveWriter = one));
  const same = async (what) => expect(`the article the same element ${what}`, await page.evaluate(() => window.liveWriter === document.querySelector('.topic-post .ProseMirror') && window.liveWriter.isConnected));

  await after(page, 'which is typed after.');
  expect('no row of tools on the page while the article has the keyboard', (await article.getByRole('toolbar', { name: 'Formatting' }).count()) === 0);
  expect('the head kept in sight while it does', (await head.evaluate((one) => getComputedStyle(one).position)) === 'sticky');
  await page.keyboard.type(' Typed live.');
  await savedSays('Saving…', 'as it is typed');
  await savedSays('Saved', 'once typing stopped');
  await kept(page, "body.includes('which is typed after. Typed live.')", 'what was typed, with nothing pressed');
  await same('once saved');
  await laid(page, 'as the article is written');
  await page.screenshot({ path: `${out}/liveedit-01-saved${looked}.png` });

  // ── One revision for a sitting, another after the page is left ─────────
  await page.keyboard.type(' Again.');
  await kept(page, "body.includes('Typed live. Again.')", 'what was typed again');
  let all = await revisions();
  expect(`the made and one sitting, got ${all.length}: ${JSON.stringify(all)}`, all.length === 2 && all[1].includes('Typed live. Again.'));
  await page.evaluate(() => {
    Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true });
    document.dispatchEvent(new Event('visibilitychange'));
    Object.defineProperty(document, 'visibilityState', { value: 'visible', configurable: true });
    document.dispatchEvent(new Event('visibilitychange'));
  });
  await after(page, 'Typed live. Again.');
  await page.keyboard.type(' Later.');
  await kept(page, "body.includes('Again. Later.')", 'what was typed after the page was left');
  all = await revisions();
  expect(`a revision of its own for the sitting after the page was left, got ${all.length}`, all.length === 3);

  // ── Ctrl and S saves at once ────────────────────────────────────────────
  await page.evaluate(() => {
    window.savedKeys = [];
    window.addEventListener('keydown', (event) => event.key === 's' && event.ctrlKey && setTimeout(() => window.savedKeys.push(event.defaultPrevented)));
  });
  await page.keyboard.type(' Kept by the keys.');
  await page.keyboard.press('Control+s');
  await kept(page, "body.includes('Kept by the keys.')", 'what Ctrl and S saved');
  const keys = await page.evaluate(() => new Promise((then) => setTimeout(() => then(window.savedKeys))));
  expect(`the browser's own save kept from happening, got ${JSON.stringify(keys)}`, keys.length === 1 && keys[0]);

  // ── Changed elsewhere ───────────────────────────────────────────────────
  // While nothing is typed: it comes into the editor where it is, the editor the same element.
  await savedSays('Saved', 'before the change elsewhere');
  let now = await bodyNow();
  await elsewhere(now.replace('which somebody else changes.', 'which somebody else changed from a terminal.'));
  await shown(writer.locator('p', { hasText: 'changed from a terminal.' }), 'the change from a terminal in the editor');
  await same('once a change made elsewhere came in');
  // While something typed is on its way: held until the change is made, then put together, both kept.
  let release = null;
  await page.route('**/api/pages/*', async (route) => {
    if (route.request().method() === 'PATCH' && release) await release;
    await route.continue();
  });
  let open;
  release = new Promise((then) => (open = then));
  await after(page, 'Kept by the keys.');
  await page.keyboard.type(' Mine at the end.');
  await savedSays('Saving…', 'while the save is held');
  now = await bodyNow();
  await elsewhere(now.replace('The first paragraph,', 'The very first paragraph,'));
  open();
  await kept(page, "body.includes('The very first paragraph,') && body.includes('Mine at the end.')", 'both changes put together');
  await shown(writer.locator('p', { hasText: 'The very first paragraph,' }), 'the change made meanwhile in the editor beside what was typed');
  expect('nothing to choose where the two did not meet', (await page.locator('.topic-choose').count()) === 0);
  await same('once two changes were put together');
  // Both changing the same lines: nothing written, and she chooses which each place says.
  release = new Promise((then) => (open = then));
  await after(page, 'Mine at the end.');
  await page.keyboard.type(' And mine.');
  await savedSays('Saving…', 'while the second save is held');
  now = await bodyNow();
  await elsewhere(now.replace('Mine at the end.', 'Theirs at the end.'));
  open();
  const choosing = page.locator('.topic-choose');
  await shown(choosing.getByRole('radio', { name: /Theirs.*Theirs at the end\./ }), 'the page asking which the place both changed says, theirs among them');
  await shown(choosing.getByRole('radio', { name: /Yours.*And mine\./ }), 'and hers');
  await kept(page, "body.includes('Theirs at the end.') && !body.includes('And mine.')", 'what was there, nothing of either written twice');
  await page.screenshot({ path: `${out}/liveedit-02-both${looked}.png` });
  expect('Save waiting for a choice', await choosing.getByRole('button', { name: 'Save what you chose' }).isDisabled());
  await choosing.getByRole('radio', { name: /Yours/ }).click();
  await choosing.getByRole('button', { name: 'Save what you chose' }).click();
  await gone(choosing, 'the choice put away once made');
  await kept(page, "body.includes('Mine at the end. And mine.') && !body.includes('Theirs at the end.')", 'hers, as she chose');
  await shown(writer.locator('p', { hasText: 'Mine at the end. And mine.' }), 'what she chose in the editor');
  release = null;
  await page.unroute('**/api/pages/*');

  // ── Formats change only the words chosen ────────────────────────────────
  await savedSays('Saved', 'before formatting');
  await choose(page, 'chosen and made bold');
  const bar = page.locator('.select-bar:not([hidden])');
  await shown(bar, 'the bar over words chosen');
  await bar.getByRole('button', { name: 'Bold', exact: true }).click();
  await shown(writer.locator('strong', { hasText: 'chosen and made bold' }), 'the words bold');
  await same('as the words are made bold');
  await kept(page, "body.includes('**chosen and made bold**')", 'the words bold');
  await same('once the bold words are saved');
  // Underline and Strikethrough, on the bar over the words chosen, as the page keeps them.
  for (const [name, tag, mark] of [['Underline', 'u', '++'], ['Strikethrough', 's', '~~']]) {
    await choose(page, 'chosen and made bold');
    await shown(bar, `the bar over words chosen, for ${name}`);
    await bar.getByRole('button', { name, exact: true }).click();
    await shown(writer.locator(tag, { hasText: 'chosen and made bold' }), `the words ${name.toLowerCase()}d on`);
    await kept(page, `body.includes('${mark}')`, `the words kept with ${mark}`);
  }
  // Across two paragraphs.
  await choose(page, 'first paragraph', 'The second');
  await shown(bar, 'the bar over words chosen across two paragraphs');
  await page.screenshot({ path: `${out}/liveedit-03-across${looked}.png` });
  await bar.getByRole('button', { name: 'Italic', exact: true }).click();
  await shown(writer.locator('p', { hasText: 'very first' }).locator('em'), 'the first paragraph’s words italic');
  await shown(writer.locator('p', { hasText: 'somebody else' }).locator('em', { hasText: 'The second' }), 'the second’s words italic');
  await same('once words across two paragraphs are italic');
  await kept(page, "body.includes('_The second_') || body.includes('*The second*')", 'both paragraphs italic');

  // ── A phone ─────────────────────────────────────────────────────────────
  const phone = await signedIn(at('Live'), PHONE);
  const small = phone.locator(`.topic-page[data-topic="${live}"]`);
  await shown(small.locator('.topic-post .ProseMirror'), 'the article as the editor on a phone');
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/liveedit-04-phone${looked}.png` });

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
