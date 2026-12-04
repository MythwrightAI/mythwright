// A whole passage commented on: words chosen over several blocks take a
// comment, and an agent named in it with @ answers under it
// (`write/selected.ts`, `anchors.ts`, `mentions.ts`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/passagecomment.mjs [out-dir]
//
// Ada's project (Learn) has a tutor, the stand-in (`cli-standin`, answering
// every turn with a fixed sentence); no agent's real program is started.
// In an article of Learn she chooses from the middle of its first paragraph
// to the middle of a list's second item: three paragraphs and a list. The
// bar over them has Comment, and nothing that asks apart from it. Comment
// begins a comment on the passage in its card in the margin; she names the
// tutor with @, chosen by Tab, and says what she asks, and the tutor's
// answer comes under it. The card stands beside the passage's first line,
// and the whole passage is marked, each block of it. A paragraph written
// above it moves it, and its marks with it. At a phone's width the same
// passage chosen has Comment, and its card is in the drawer's Comments.
// The environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK`
// among them).
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { execFile, spawn } from 'node:child_process';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'passagecomment-data');
const home = join(out, 'passagecomment-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const answer = join(home, 'answer.txt');
await writeFile(answer, 'It shows that every crate is weighed twice, once in and once out.\n');

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `answerer=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const ARTICLE = [
  '## A worked example',
  '',
  'First we weigh the crates as they come in, every one of them.',
  '',
  'Then we weigh them again as they go out.',
  '',
  'What was lost between the two is the season’s loss.',
  '',
  '- the north shed loses least',
  '- the south shed loses most',
  '',
  'That is the whole of the method.',
  '',
].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Learn');
  await cli('agent', 'add', 'tutor', '--adapter', 'answerer', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');
  await cli('page', 'make', '--discussion', 'Weighing', '--body', ARTICLE, '--project', 'learn');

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
  const shown = async (locator, what, timeout = 10000) => {
    await locator.waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/Weighing`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'whole of the method' }), 'the article, written in place');
    // Chosen in the room's editor, not the one drawn while it joins.
    await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });
    return page;
  };
  /** Chooses from `from` in one block to the end of `to` in another, as the browser's selection, until the bar is over them. */
  const choosePassage = async (page, from, to) => {
    for (let tries = 0; tries < 3; tries++) {
      await page.evaluate(
        ([from, to]) => {
          const root = document.querySelector('.topic-post .ProseMirror');
          const find = (words) => {
            const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
            for (let text = walk.nextNode(); text; text = walk.nextNode()) {
              const at = text.textContent.indexOf(words);
              if (at >= 0) return [text, at];
            }
            throw new Error(`no ${words}`);
          };
          const [start, at] = find(from);
          const [end, there] = find(to);
          start.parentElement.scrollIntoView({ block: 'center' });
          root.focus();
          const range = document.createRange();
          range.setStart(start, at);
          range.setEnd(end, there + to.length);
          document.getSelection().removeAllRanges();
          document.getSelection().addRange(range);
        },
        [from, to],
      );
      const now = await page
        .waitForFunction(() => document.querySelector('.select-bar:not([hidden])') !== null && document.getSelection()?.toString().includes('\n'), null, { timeout: 3000 })
        .then(
          () => true,
          () => false,
        );
      if (now) return;
    }
    throw new Error(`expected the passage from “${from}” to “${to}” chosen, with the bar over it`);
  };
  const bar = (page) => page.locator('.select-bar:not([hidden])');

  // ── Three paragraphs and a list chosen: Comment, and no Ask beside it ──
  const page = await signedIn({ viewport: { width: 1440, height: 900 } });
  await choosePassage(page, 'every one of them.', 'the south shed');
  await shown(bar(page).getByRole('button', { name: 'Comment', exact: true }), 'Comment on the bar over a passage of several blocks');
  expect('no Ask on the bar: a comment that names an agent asks it', (await bar(page).getByRole('button', { name: 'Ask', exact: true }).count()) === 0);
  await page.screenshot({ path: `${out}/passagecomment-01-bar${looked}.png` });

  // ── Comment: the tutor named with @, and its answer under it ────────────
  await bar(page).getByRole('button', { name: 'Comment', exact: true }).click();
  const card = page.locator('.topic-margin-card.active .words-thread');
  const box = card.getByRole('textbox', { name: 'Add a comment' });
  await shown(box, "the passage's card in the margin, with its box");
  await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === 'Add a comment', null, { timeout: 10000 });
  expect(`the card about the whole passage, got ${await card.locator('.words-thread-on').textContent()}`, (await card.locator('.words-thread-on').textContent()).includes('every one of them'));
  await box.pressSequentially('@tut');
  await shown(page.getByRole('listbox').getByRole('option', { name: /@tutor/ }), 'the tutor offered as @ is typed');
  await page.keyboard.press('Tab');
  await page.waitForFunction(() => document.activeElement?.value === '@tutor ', null, { timeout: 10000 }).catch(async () => {
    throw new Error(`expected the tutor named by Tab, got ${JSON.stringify(await box.inputValue())}`);
  });
  await box.pressSequentially('what does this show?');
  await page.keyboard.press('Enter');
  await shown(page.locator('.topic-margin-card .comment', { hasText: 'what does this show?' }), 'the question said, in its card');
  await shown(page.locator('.topic-margin-card .comment', { hasText: 'weighed twice' }), "the tutor's answer under it", 60000);
  await page.keyboard.press('Escape');

  // ── The whole passage marked, its card beside its first line ────────────
  const marked = () =>
    page.evaluate(() => {
      const marks = [...document.querySelectorAll('.topic-post .ProseMirror .commented')];
      const blocks = new Set(marks.map((one) => one.closest('p, li')?.textContent ?? ''));
      return { blocks: [...blocks], top: Math.min(...marks.map((one) => one.getBoundingClientRect().top)), said: marks.map((one) => one.textContent).join('') };
    });
  // Marked as what was said on it is read: asked of the page once its marks are drawn.
  await page.waitForFunction(() => new Set([...document.querySelectorAll('.topic-post .ProseMirror .commented')].map((one) => one.closest('p, li'))).size >= 5, null, { timeout: 10000 }).catch(() => {
    throw new Error('expected every block of the passage marked');
  });
  const before = await marked();
  expect(`every block of the passage marked, got ${JSON.stringify(before.blocks)}`, before.blocks.length === 5 && before.blocks.some((one) => one.includes('south shed')) && before.blocks.some((one) => one.includes('Then we weigh')));
  await shown(page.locator('.topic-margin-card .comment', { hasText: 'weighed twice' }), 'the question and its answer in its card, put back among the others');
  const cardTop = (await page.locator('.topic-margin-card').first().boundingBox()).y;
  expect(`its card beside the passage's first line, at ${cardTop} for ${before.top}`, Math.abs(cardTop - before.top) <= 24);
  await page.screenshot({ path: `${out}/passagecomment-02-answered${looked}.png` });

  // ── A paragraph written above it: the passage and its marks move with it ──
  // The cursor at the end of the heading over it, nothing chosen, before anything is typed: the passage chosen
  // a moment ago is not what Enter takes.
  const heading = page.locator('.topic-post .ProseMirror h2', { hasText: 'A worked example' });
  for (let tries = 0; ; tries++) {
    await heading.click();
    await page.keyboard.press('End');
    // There and staying there: an editor given the keyboard again puts back, a moment later, what it had chosen
    // where it has not heard yet where the press put the cursor.
    const there = await page
      .evaluate(
        () =>
          new Promise((done) => {
            let held = 0;
            let frames = 0;
            const look = () => {
              const at = document.getSelection();
              const inHeading = at?.isCollapsed && at.anchorNode && (at.anchorNode.nodeType === 1 ? at.anchorNode : at.anchorNode.parentElement)?.closest('h2') !== null;
              held = inHeading ? held + 1 : 0;
              if (held >= 6) return done(true);
              if (++frames > 180) return done(false);
              requestAnimationFrame(look);
            };
            requestAnimationFrame(look);
          }),
      );
    if (there) break;
    if (tries === 2) throw new Error('expected the cursor at the end of the heading');
  }
  await page.keyboard.press('Enter');
  await page.keyboard.type('A line written above it.');
  await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'A line written above it.' }), 'the line written above it');
  await page.waitForFunction(() => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', null, { timeout: 15000 });
  await page.waitForFunction((top) => {
    const marks = [...document.querySelectorAll('.topic-post .ProseMirror .commented')];
    return marks.length > 0 && Math.min(...marks.map((one) => one.getBoundingClientRect().top)) > top;
  }, before.top, { timeout: 10000 }).catch(() => undefined);
  const after = await marked();
  expect(`the passage marked as it was, below where it was, got ${JSON.stringify(after)} after ${JSON.stringify(before)}`, after.said === before.said && after.blocks.length === 5 && after.top > before.top);

  // ── At a phone's width: Comment, and the card in the drawer's Comments ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await choosePassage(phone, 'Then we weigh', 'season’s loss.');
  await shown(bar(phone).getByRole('button', { name: 'Comment', exact: true }), 'Comment on the bar on a phone');
  await bar(phone).getByRole('button', { name: 'Comment', exact: true }).tap();
  const aside = phone.locator('.topic-words-aside .words-thread');
  await shown(aside.getByRole('textbox', { name: 'Add a comment' }), "on a phone, the passage's card in the drawer's Comments");
  const sideways = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways on a phone, got ${sideways}`, sideways <= 0);
  await phone.screenshot({ path: `${out}/passagecomment-03-phone${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/passagecomment-failed${looked}.png` }).catch(() => undefined);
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
