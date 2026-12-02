// A topic's page written by two people at once, as Google Docs is.
//
//   DAEMON=../target/debug/factory node scripts/together.mjs [out-dir]
//
// Ada owns the factory and invites Nell; a terminal makes an article of three
// paragraphs (Together). Both open it, each in a browser of their own. Each
// head shows the other's face in a colour of its own, which says who it is
// and what they are doing. Nell's cursor, put in the article, is drawn in
// Ada's in her colour with a flag naming her, and a few words she chooses
// are marked there. What Nell types arrives in Ada's article as it is
// typed, Ada's the same element throughout. Both typing at once at the same
// place come to the same text on both pages, with the words of both. A whole
// text an agent saves from a terminal (a line of the third paragraph
// changed) comes into both pages, put together with what they typed, and the
// daemon then keeps what both pages show. Stopped and started again in the
// middle of it, the daemon has no room: what Ada types next is saved, and
// arrives in Nell's page, and both carry on. Nothing of either head lies over
// anything else. The environment variables are those of walkthrough.mjs
// (`SCHEME`, `LOOK` among them).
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
const data = join(out, 'together-data');
const home = join(out, 'together-home');
const hers = join(out, 'together-home-nell');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const started = async (listen) => {
  const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', listen, '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(daemon);
  return { daemon, url: await saysWhere(daemon) };
};
let { daemon, url } = await started('127.0.0.1:0');
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

const BODY = ['The first paragraph, where both type at once.', '', 'The second paragraph, where Nell puts her cursor.', '', 'The third paragraph, which an agent changes.', ''].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Together', '--body', BODY, '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.body ?? '';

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
  const signedIn = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(`${url}/topic/Together`);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const writerOf = (page) => page.locator(`.topic-page[data-topic="${topic}"] .topic-post .ProseMirror`);
  // What the article says: each paragraph's words, without the flags of others' carets drawn among them.
  const textOf = (page) =>
    writerOf(page).evaluate((one) =>
      [...one.querySelectorAll('p')]
        .map((line) => {
          const copy = line.cloneNode(true);
          for (const flag of copy.querySelectorAll('.live-caret')) flag.remove();
          return copy.textContent;
        })
        .join('\n'),
    );
  /** Waits until both pages show the same text, which `holds` says is the one: asked of each a fifth of a second apart, for fifteen seconds at most. */
  const agreed = async (holds, what) => {
    let said = [];
    for (let asked = 0; asked < 75; asked += 1) {
      said = [await textOf(ada), await textOf(her)];
      if (said[0] === said[1] && holds(said[0])) return said[0];
      await new Promise((then) => setTimeout(then, 200));
    }
    throw new Error(`expected both pages to show the same text, ${what}; got\n  Ada:  ${JSON.stringify(said[0])}\n  Nell: ${JSON.stringify(said[1])}`);
  };
  /** Puts the cursor at the end of the paragraph saying `words`, or chooses `words`, in a page's article. */
  const put = (page, words, choose = false) =>
    page.evaluate(
      ([words, choose]) => {
        const root = document.querySelector('.topic-post .ProseMirror');
        root.focus();
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(words);
          if (at < 0) continue;
          const range = document.createRange();
          if (choose) {
            range.setStart(text, at);
            range.setEnd(text, at + words.length);
          } else {
            range.selectNodeContents(text.parentElement.closest('p'));
            range.collapse(false);
          }
          document.getSelection().removeAllRanges();
          document.getSelection().addRange(range);
          return;
        }
        throw new Error(`no ${words}`);
      },
      [words, choose],
    );

  const ada = await signedIn('ada@example.com');
  const her = await signedIn('nell@example.com');
  await shown(writerOf(ada).locator('p', { hasText: 'The first paragraph' }), "the article on Ada's page");
  await shown(writerOf(her).locator('p', { hasText: 'The first paragraph' }), "the article on Nell's page");
  await writerOf(ada).evaluate((one) => (window.liveWriter = one));

  // ── Who is here ─────────────────────────────────────────────────────────
  const faceOn = (page, name) => page.locator('.topic-page-head .live-faces .live-face', { hasText: name });
  await shown(faceOn(ada, 'NE'), "Nell's face at the head of Ada's page");
  await shown(faceOn(her, 'AD'), "Ada's face at the head of Nell's page");
  expect(`Nell's face saying who she is, got ${await faceOn(ada, 'NE').getAttribute('title')}`, (await faceOn(ada, 'NE').getAttribute('title')).startsWith('Nell, '));
  const colours = [await faceOn(ada, 'NE').evaluate((one) => getComputedStyle(one).backgroundColor), await faceOn(her, 'AD').evaluate((one) => getComputedStyle(one).backgroundColor)];
  expect(`each in a colour of their own, got ${colours.join(' and ')}`, colours[0] !== colours[1]);

  // ── Nell's cursor and choice, in Ada's page ─────────────────────────────
  await put(her, 'where Nell puts her cursor.');
  const caret = writerOf(ada).locator('.live-caret');
  await shown(writerOf(ada).locator('.live-caret[data-name="Nell"]'), "Nell's caret in Ada's article, flagged with her name");
  expect('the flag drawn with her name', (await caret.evaluate((one) => getComputedStyle(one, '::after').content)) === '"Nell"');
  await shown(faceOn(ada, 'NE').and(ada.locator('[title*="editing the article"]')), "Nell's face saying she is editing the article");
  const line = await writerOf(ada).locator('p', { hasText: 'where Nell puts her cursor.' }).boundingBox();
  const there = await caret.boundingBox();
  expect(`her caret on that line, at its end, got ${JSON.stringify({ there, line })}`, there.y >= line.y - 4 && there.y <= line.y + line.height && there.x > line.x + line.width / 2);
  await put(her, 'second paragraph', true);
  await shown(writerOf(ada).locator('.live-chosen', { hasText: 'second paragraph' }), "the words Nell chose marked in Ada's article");
  await ada.screenshot({ path: `${out}/together-01-here${looked}.png` });
  const wrong = await pageCrowded(ada, '.topic-page-head');
  expect(`nothing of Ada's head over anything else: ${wrong.join('; ')}`, wrong.length === 0);

  // ── What Nell types arrives ─────────────────────────────────────────────
  await put(her, 'where Nell puts her cursor.');
  await her.keyboard.type(' Typed by Nell.');
  await agreed((text) => text.includes('her cursor. Typed by Nell.'), 'with what Nell typed');
  expect("Ada's article the same element as Nell's words arrive", await ada.evaluate(() => window.liveWriter === document.querySelector('.topic-post .ProseMirror')));

  // ── Both at once, at the same place ─────────────────────────────────────
  await put(ada, 'where both type at once.');
  await put(her, 'where both type at once.');
  await Promise.all([ada.keyboard.type(' Ada was here.', { delay: 15 }), her.keyboard.type(' Nell was here.', { delay: 15 })]);
  const both = await agreed((text) => text.includes('Ada was here.') && text.includes('Nell was here.'), 'with the words of both, typed at once');
  expect(`the first paragraph holding both, got ${both.split('\n')[0]}`, both.split('\n')[0].startsWith('The first paragraph, where both type at once.'));
  await ada.screenshot({ path: `${out}/together-02-both${looked}.png` });

  // ── An agent's whole text ───────────────────────────────────────────────
  const saved = async (holds, what) => {
    let body = '';
    for (let asked = 0; asked < 75; asked += 1) {
      body = await bodyNow();
      if (holds(body)) return body;
      await new Promise((then) => setTimeout(then, 200));
    }
    throw new Error(`expected the daemon to keep ${what}, got ${JSON.stringify(body)}`);
  };
  await saved((body) => body.includes('Ada was here.') && body.includes('Nell was here.') && body.includes('Typed by Nell.'), 'what both typed');
  const before = await bodyNow();
  await cli('record', 'set', topic, `body=${before.replace('which an agent changes.', 'which an agent changed, saving its whole text.')}`);
  await agreed((text) => text.includes('saving its whole text.') && text.includes('Ada was here.') && text.includes('Typed by Nell.'), "with the agent's change put together with what both typed");
  const kept = await saved((body) => body.includes('saving its whole text.'), "the agent's change");
  expect('nothing of either lost', kept.includes('Ada was here.') && kept.includes('Nell was here.') && kept.includes('Typed by Nell.'));

  // ── The daemon started again in the middle of it ────────────────────────
  const port = new URL(url).port;
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  ({ daemon, url } = await started(`127.0.0.1:${port}`));
  await put(ada, 'saving its whole text.');
  await ada.keyboard.type(' After the restart.');
  await agreed((text) => text.includes('saving its whole text. After the restart.'), 'once the daemon was started again');
  await saved((body) => body.includes('After the restart.'), 'what was typed after it was started again');
  await her.screenshot({ path: `${out}/together-03-again${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
