// A comment shows an agent working on its answer (`views/turnsunder.tsx`,
// `replying.ts`), followed from the turns' events as they come.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/turnsunder.mjs [out-dir]
//
// Ada's project (Learn) has three stand-in agents (`cli-standin`); no
// agent's real program is started. `slow` answers only when this check lets
// it go (it waits at an address the check listens at), `broken` ends badly
// every time, and `sleepy` is stopped. On words of an article she asks each.
// Under slow's comment, in its card in the margin, it says slow is
// answering, with a mark that turns and how long so far, and the same in the
// drawer's Comments; let go, its answer comes under it and the line is gone.
// Under broken's, why it could not, with Try again, which asks it again in
// the same words. Under sleepy's, at once, that nobody named will answer. On
// a card, slow asked in its comments says the same there. At a phone's width
// the drawer's Comments say it too. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { execFile, spawn } from 'node:child_process';
import { createServer } from 'node:net';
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
const data = join(out, 'turnsunder-data');
const home = join(out, 'turnsunder-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const answer = join(home, 'answer.txt');
await writeFile(answer, 'The crates are weighed twice, once in and once out.\n');

// Where slow waits to be let go: each of its turns connects, says who it is, and waits for a line.
const waiting = [];
const holder = createServer((socket) => waiting.push(socket));
await new Promise((up) => holder.listen(0, '127.0.0.1', up));
const at = `127.0.0.1:${holder.address().port}`;
const letGo = () => {
  for (const socket of waiting.splice(0)) socket.end('go\n');
};

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  [
    'serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off',
    '--command', `slowpoke=${standin} swallow held ${at} slow says ${answer}`,
    '--command', `breaker=${standin} swallow err broken exit 3`,
  ],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const ARTICLE = ['Each crate is weighed as it comes in.', '', 'The ledger is kept by the week.', '', 'Nobody counts the sheds twice.', ''].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Learn');
  await cli('apply', 'std/board', '--project', 'learn');
  await cli('agent', 'add', 'slow', '--adapter', 'slowpoke', '--project', 'learn', '--template', 'helper', '--yes');
  await cli('agent', 'add', 'broken', '--adapter', 'breaker', '--project', 'learn', '--template', 'helper', '--yes');
  await cli('agent', 'add', 'sleepy', '--project', 'learn', '--template', 'helper', '--yes');
  await cli('agent', 'stop', 'sleepy');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Weighing', '--body', ARTICLE, '--project', 'learn', '--json')).stdout).id;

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
  const shown = async (locator, what, timeout = 15000) => {
    await locator.waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (how, to = `${url}/topic/Weighing`) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post :is(.ProseMirror, .topic-doc-read) p', { hasText: 'Nobody counts' }).first(), 'the article');
    return page;
  };
  const card = (page, words) => page.locator('.topic-margin-card', { has: page.locator('.words-thread-on', { hasText: words }) });

  // ── Asked while the page is open: slow answering, its time so far ───────
  const page = await signedIn({ viewport: { width: 1440, height: 900 } });
  await cli('record', 'comment', topic, '--on', 'weighed as it comes in', '@slow how is it weighed?');
  const slow = card(page, 'weighed as it comes in');
  await shown(slow.locator('.turn-under.is-answering', { hasText: /^slow is answering… \d+s$/ }), 'slow said to be answering, with how long so far, under its comment');
  expect('a mark that turns while it answers', (await slow.locator('.turn-under-mark').count()) === 1 && (await slow.locator('.turn-under-mark').evaluate((one) => getComputedStyle(one).animationName)) !== 'none');
  await page.screenshot({ path: `${out}/turnsunder-01-answering${looked}.png` });

  // The same in the drawer's Comments, under the chain it was asked in.
  await page.locator('.topic-top .topic-drawer-open').click();
  await page.getByRole('tab', { name: /Comments/ }).click();
  const chain = page.locator('.topic-talk .topic-reply.on-words', { has: page.locator('.topic-reply-on q', { hasText: 'weighed as it comes in' }) });
  await shown(chain.locator('.turn-under.is-answering', { hasText: 'slow is answering' }), "slow answering in the drawer's Comments too");
  await page.screenshot({ path: `${out}/turnsunder-02-drawer${looked}.png` });
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // Let go: its answer under it, and nothing said of it any more.
  letGo();
  await shown(slow.locator('.comment', { hasText: 'weighed twice' }), "slow's answer under its comment", 60000);
  await slow.locator('.turns-under').waitFor({ state: 'detached', timeout: 15000 }).catch(() => {
    throw new Error('expected nothing said of slow once it has answered');
  });

  // ── Broken: why, and Try again ──────────────────────────────────────────
  await cli('record', 'comment', topic, '--on', 'kept by the week', '@broken why by the week?');
  const broken = card(page, 'kept by the week');
  await shown(broken.locator('.turn-under.is-failed', { hasText: /^broken could not answer: / }), 'why broken could not answer, under its comment', 60000);
  await shown(broken.getByRole('button', { name: 'Try again', exact: true }), 'Try again beside it');
  await page.screenshot({ path: `${out}/turnsunder-03-failed${looked}.png` });
  await broken.getByRole('button', { name: 'Try again', exact: true }).click();
  // Asked again: said a second time in the same words, as the topic's history has it (its card folds what is long).
  const asked = async () => JSON.parse((await cli('board', 'history', topic, '--json')).stdout).history.filter((line) => line.topic === 'record.commented' && line.data?.body === '@broken why by the week?').length;
  for (let tries = 0; (await asked()) < 2; tries += 1) {
    if (tries > 50) throw new Error('expected Try again to ask it again in the same words');
    await page.evaluate(() => new Promise((then) => setTimeout(then, 200)));
  }
  await shown(broken.locator('.turn-under.is-failed'), 'why it could not, said again once asked again and failed again', 60000);

  // ── Sleepy: nobody named will answer, at once ───────────────────────────
  await cli('record', 'comment', topic, '--on', 'counts the sheds', '@sleepy are you there?');
  const sleepy = card(page, 'counts the sheds');
  await shown(sleepy.locator('.turn-under.is-silent', { hasText: 'Nobody named will answer: sleepy is stopped.' }), 'said at once that nobody named will answer');
  await page.screenshot({ path: `${out}/turnsunder-04-silent${looked}.png` });

  // ── On a card: slow asked in its comments ───────────────────────────────
  await cli('board', 'add', 'learn', 'Weigh the crates');
  await page.evaluate(() => (location.hash = '#/board/learn'));
  await page.locator('.board .card', { hasText: 'Weigh the crates' }).click();
  const drawer = page.locator('.drawer[data-rest]');
  await drawer.waitFor();
  await drawer.getByRole('tab', { name: /Comments/ }).click();
  await cli('record', 'comment', 'learn-1', '@slow how many crates?');
  await shown(drawer.locator('.turn-under', { hasText: /^slow is (waiting its turn|answering… \d+s)$/ }), "slow said to be at it under the card's comments");
  await page.screenshot({ path: `${out}/turnsunder-05-card${looked}.png` });
  letGo();
  await drawer.locator('.turns-under').waitFor({ state: 'detached', timeout: 60000 }).catch(() => {
    throw new Error("expected nothing said of slow on the card once it has answered");
  });

  // ── At a phone's width: in the drawer's Comments ────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await cli('record', 'comment', topic, '--on', 'Each crate', '@slow and on a phone?');
  await phone.locator('.topic-top .topic-drawer-open').tap();
  await phone.getByRole('tab', { name: /Comments/ }).tap();
  const onPhone = phone.locator('.topic-talk .topic-reply.on-words', { has: phone.locator('.topic-reply-on q', { hasText: 'Each crate' }) });
  await shown(onPhone.locator('.turn-under', { hasText: /^slow is (waiting its turn|answering… \d+s)$/ }), "on a phone, slow said to be at it in the drawer's Comments");
  const sideways = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways on a phone, got ${sideways}`, sideways <= 0);
  await phone.screenshot({ path: `${out}/turnsunder-06-phone${looked}.png` });
  letGo();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/turnsunder-failed${looked}.png` }).catch(() => undefined);
} finally {
  letGo();
  holder.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
