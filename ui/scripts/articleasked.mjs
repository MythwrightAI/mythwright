// Words of a link's article commented on in the drawer, and an agent asked to check them (card 1272).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/articleasked.mjs [out-dir]
//
// Ada's page Reading links to a story on a stand-in site on the machine's own loopback (which the `offline` gate
// lets be asked); scout is a stand-in agent (`cli-standin cat`, saying back what it is handed). Opened beside the
// page, the story's words are chosen and Comment pressed on the bar over them; a comment naming scout is said in the
// card at the drawer's foot. The words are marked, the thread is listed under Comments on this article, and scout's
// answer, which is what it was handed (the article's words, the words quoted, and none of the page's own), is in the
// thread. At 1280 and at a phone's 390, each on words of its own, nothing of the drawer over anything else; at 1280
// the comment is among the page's own Comments too, quoting the words, and pressed opens the article beside again.
// The environment variables are those of walkthrough.mjs.
import { access, mkdir, readdir, rm } from 'node:fs/promises';
import { execFile, spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'articleasked-data');
const home = join(out, 'articleasked-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `echo=${standin} cat`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const STORY = `<!doctype html><html><head><title>The story | Example</title><meta property="og:title" content="How queues back up"><meta property="og:site_name" content="Example Journal"></head>
  <body><nav><a href="/">Home</a></nav><article><h1>How queues back up</h1>
  <p>A queue backs up when work comes faster than it goes, and the tail is where that shows first, as the notes say.</p>
  <p>Half of all waiting happens in the last tenth of the queue, which is where anybody who measures should look.</p>
  <p>And then the closing paragraph, long enough to be read as part of the article, which it is, with a comma.</p>
  </article><footer><p>The footer of the site.</p></footer></body></html>`;
const site = createServer((request, answer) => {
  if (request.url !== '/story') return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': 'text/html', 'x-frame-options': 'DENY' }).end(STORY);
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;
const PAGE_ONLY = 'Only the page says the shelf is oak.';

let failed = null;
let browser = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'articleasked', '--json')).stdout).token;
  const turned = await fetch(`${url}/api/icons/fetching`, { method: 'PUT', body: JSON.stringify({ on: true }), headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  if (!turned.ok) throw new Error(`fetching was not turned on: ${await turned.text()}`);
  const body = `${PAGE_ONLY} Today: [the story](${where}/story).\n`;
  const reading = JSON.parse((await cli('page', 'make', '--discussion', 'Reading', '--body', body, '--json')).stdout).id;
  await cli('agent', 'add', 'scout', '--adapter', 'echo', '--template', 'helper', '--yes');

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
  const shown = async (locator, what, timeout = 10000) => {
    await locator.waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };

  for (const [width, height, called, words, asking] of [
    [1280, 860, 'wide', 'the tail is where that shows first', 'can you confirm this?'],
    [390, 800, 'phone', 'Half of all waiting happens in the last tenth', 'is this so?'],
  ]) {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: process.env.SCHEME ?? 'dark', hasTouch: width < 600 });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/${encodeURIComponent(reading)}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const writer = page.locator(`.topic-page[data-topic="${reading}"] .topic-post .ProseMirror`);
    await shown(writer.locator('p', { hasText: 'Today:' }), 'the page, written in place');
    await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });

    // ── The link opened beside the page: the story's words in the drawer ──
    await writer.locator(`a[href="${where}/story"]`).click();
    await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).click();
    const drawn = page.locator('.drawer .article-read');
    await shown(drawn.locator('.article-words p', { hasText: words }), `the story's words in the drawer at ${width}`);
    // Settled where it slides in, before anything is chosen in it.
    await page.locator('.drawer').evaluate((drawer) => Promise.all(drawer.getAnimations({ subtree: true }).map((one) => one.finished)));

    // ── Words chosen: the bar over them, with Comment ─────────────────────
    const bar = page.locator('.article-words-bar:not([hidden])');
    for (let tries = 0; ; tries++) {
      await page.evaluate((words) => {
        const block = [...document.querySelectorAll('.drawer .article-words p')].find((one) => one.textContent.includes(words));
        const text = [...block.childNodes].find((node) => node.nodeType === Node.TEXT_NODE && node.data.includes(words));
        const at = text.data.indexOf(words);
        const range = document.createRange();
        range.setStart(text, at);
        range.setEnd(text, at + words.length);
        document.getSelection().removeAllRanges();
        document.getSelection().addRange(range);
      }, words);
      const there = await bar.getByRole('button', { name: 'Comment', exact: true }).waitFor({ timeout: 3000 }).then(() => true, () => false);
      if (there) break;
      if (tries === 3) throw new Error(`expected Comment on the bar over the words chosen at ${width}`);
    }
    await page.screenshot({ path: `${out}/articleasked-1-chosen-${called}${looked}.png` });
    if (width < 600) await bar.getByRole('button', { name: 'Comment', exact: true }).tap();
    else await bar.getByRole('button', { name: 'Comment', exact: true }).click();

    // ── A comment naming scout, said in the card at the drawer's foot ─────
    const card = page.locator('.drawer .article-thread .words-thread');
    const box = card.getByRole('textbox', { name: 'Add a comment' });
    await shown(box, `the card on the words chosen, with its box, at ${width}`);
    expect(`the card about the words chosen, got ${await card.locator('.words-thread-on').textContent()}`, (await card.locator('.words-thread-on').textContent()).includes(words));
    await box.click();
    await box.pressSequentially('@sco');
    await shown(page.getByRole('listbox').getByRole('option', { name: /@scout/ }), 'scout offered as @ is typed');
    await page.keyboard.press('Tab');
    await page.waitForFunction(() => document.activeElement?.value === '@scout ', null, { timeout: 10000 }).catch(async () => {
      throw new Error(`expected scout named by Tab, got ${JSON.stringify(await box.inputValue())}`);
    });
    await box.pressSequentially(asking);
    await page.keyboard.press('Enter');
    await shown(card.locator('.comment', { hasText: asking }).first(), `the comment said, in its card, at ${width}`);

    // ── scout's answer in the thread: the story it was handed, and the words, and nothing of the page ──
    const answer = card.locator('.comment', { hasText: 'The words commented on' });
    await shown(answer, "scout's answer in the thread", 60000);
    const said = await answer.textContent();
    expect(`scout handed the story's words (${said.slice(0, 400)})`, said.includes('How queues back up') && said.includes('closing paragraph') && said.includes(words));
    expect('scout handed nothing of the page', !said.includes('shelf is oak'));

    // ── The words marked, and the thread listed after the story ───────────
    await page.waitForFunction(() => {
      const marks = (name) => globalThis.CSS?.highlights?.get(name)?.size ?? 0;
      return marks('commented-article') + marks('commented-article-open') >= 1;
    }, null, { timeout: 10000 }).catch(() => {
      throw new Error(`expected the words commented on marked in the story at ${width}`);
    });
    const listed = page.locator('.drawer .article-comments li', { hasText: words });
    await shown(listed, `the thread listed under Comments on this article at ${width}`);
    const crowded = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else at ${width}: ${crowded.join('; ')}`, crowded.length === 0);
    await page.screenshot({ path: `${out}/articleasked-2-answered-${called}${looked}.png` });

    // ── Closed, and opened again from its list: the same thread ───────────
    await card.getByRole('button', { name: 'Close the comments' }).click();
    await card.waitFor({ state: 'detached' });
    await listed.getByRole('button').click();
    await shown(card.locator('.comment', { hasText: asking }).first(), 'the thread opened again from the list');
    // ── Among the page's own Comments, quoting the article's words: pressed, the article is opened beside again ──
    if (width >= 600) {
      await card.getByRole('button', { name: 'Close the comments' }).click();
      await openPane(page, 'comments', "the page's Comments in the drawer");
      const quoted = page.locator('.drawer .topic-reply-on', { hasText: words }).first();
      await shown(quoted, "the article's comment among the page's, quoting its words");
      expect(`it not said to be about words no longer there (${await quoted.textContent()})`, !(await quoted.textContent()).includes('no longer there'));
      await quoted.click();
      await shown(page.locator('.drawer .article-words p', { hasText: words }), "the article opened beside again from the page's Comments");
    }
    await context.close();
  }
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log(`articleasked: words of an article commented on beside its page, an agent asked there answering in the thread, at 1280 and 390; pictures in ${out}`);
} catch (err) {
  failed = err;
  if (shownLast) await shownLast.screenshot({ path: `${out}/articleasked-failed${looked}.png` }).catch(() => {});
} finally {
  await browser?.close();
  site.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => (daemon.exitCode !== null ? gone() : daemon.on('exit', gone)));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
