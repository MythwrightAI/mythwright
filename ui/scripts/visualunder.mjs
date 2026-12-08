// Simulate on a page of a project with several environments (card 1162):
// what is applied for such a project runs under one of them, so the
// drawer asks which before the visual is asked for, and then makes it
// under the one chosen, and says it under Made under from then on.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/visualunder.mjs [out-dir]
//
// Ada makes a project (Shop) with the environments dev and prod, whose
// tutor is the stand-in, and an article in it. Words chosen and Simulate
// pressed, the drawer opens at Visual asking for the environment; prod
// chosen and Make it pressed, the visual is made and plays, and its
// blueprint ran under prod; WIDTH=390 plays it at a phone's width. With BEFORE=1 it only pictures what a program
// from before the card showed (the daemon's refusal), and checks nothing.
// No agent's real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'visualunder-data');
const home = join(out, 'visualunder-home');
const before = process.env.BEFORE === '1';
const side = before ? 'before' : 'after';
// Played at a phone's width with WIDTH=390.
const width = Number(process.env.WIDTH ?? 1280);

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const VISUAL = `<!doctype html><meta charset="utf-8"><title>Prices</title>
<style>body{margin:0;font:14px sans-serif;background:#16181d;color:#e8e8e8}</style>
<p id="said">Prices rise as stock runs out.</p>
<script>parent.postMessage({ visual: 'time', at: 0, playing: false }, '*');</script>`;
const answer = join(home, 'answer.txt');
await writeFile(answer, `Here it is.\n\n\`\`\`html\n${VISUAL}\n\`\`\`\n`);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `visualiser=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('agent', 'add', 'tutor', '--adapter', 'visualiser', '--project', 'shop', '--role', 'tutor', '--template', 'helper', '--yes');
  for (const name of ['dev', 'prod']) await cli('project', 'environment', 'shop', name, 'add');
  const article = 'Prices rise as stock runs out.\n\nA sale brings them down again.\n';
  const topic = JSON.parse((await cli('page', 'make', 'Prices', '--body', article, '--project', 'shop', '--json')).stdout).id;
  const visualsNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.visuals ?? [];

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
  const until = async (what, ok) => {
    for (let tries = 0; tries < 150; tries++) {
      if (await ok()) return;
      await new Promise((then) => setTimeout(then, 100));
    }
    throw new Error(`expected ${what}`);
  };
  /** The page as it is now, as `name`, at the width it is played at. */
  const pictured = async (page, name) => {
    // Pictured once the drawer has come to rest where it slides in.
    await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 });
    await page.screenshot({ path: `${out}/visualunder-${name}-${side}-${width}.png` });
  };

  const context = await browser.newContext({ viewport: { width, height: width < 600 ? 844 : 800 }, colorScheme: 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/topic/Prices`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const writer = page.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'stock runs out' }), 'the article, written in place');
  const bar = page.locator('.select-bar:not([hidden])');
  const pane = page.locator('.visual-pane');

  /** Chooses `words` in the article, and waits until they are chosen with the bar over them. */
  const choose = async (words) => {
    for (let tries = 0; tries < 3; tries++) {
      await page.evaluate((words) => {
        const root = document.querySelector('.topic-post .ProseMirror');
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let text = walk.nextNode(); text; text = walk.nextNode()) {
          const at = text.textContent.indexOf(words);
          if (at < 0) continue;
          root.focus();
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + words.length);
          document.getSelection().removeAllRanges();
          document.getSelection().addRange(range);
          return;
        }
      }, words);
      const now = await page
        .waitForFunction((words) => document.getSelection()?.toString() === words && document.querySelector('.select-bar:not([hidden])') !== null, words, { timeout: 3000 })
        .then(
          () => true,
          () => false,
        );
      if (now) return;
    }
    throw new Error(`expected “${words}” chosen, with the bar over them`);
  };

  await choose('stock runs out');
  await bar.getByRole('button', { name: 'Simulate', exact: true }).click();
  if (before) {
    // What a program from before said: the daemon's refusal, and nothing made.
    await shown(page.getByText(/runs everything under one of its environments/).first(), 'the refusal said', 15000).catch(() => undefined);
    await pictured(page, 'asked');
  } else {
    // ── Asked which environment first, in the drawer ──────────────────────
    const under = pane.locator('form.visual-under');
    await shown(under, 'the drawer asking which environment it is made under');
    expect('the question naming the project', ((await under.textContent()) ?? '').includes('shop runs everything under one of its environments'));
    expect('nothing asked yet', (await visualsNow()).length === 0);
    expect('Make it closed until one is chosen', await under.getByRole('button', { name: 'Make it', exact: true }).isDisabled());
    const wrong = await pageCrowded(page, '.topic-page');
    expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
    await pictured(page, 'asked');

    // ── Chosen, made under it ─────────────────────────────────────────────
    await under.getByRole('combobox', { name: 'Environment' }).selectOption('prod');
    await under.getByRole('button', { name: 'Make it', exact: true }).click();
    await shown(page.locator('.visual-pane[data-status="made"] .visual-stage iframe'), 'the visual made and playing', 30000);
    await until('one visual kept, made', async () => {
      const now = await visualsNow();
      return now.length === 1 && now[0].status === 'made';
    });
    const listed = JSON.parse((await cli('processes', '--all', '--project', 'shop', '--json')).stdout);
    const ran = (listed.instances ?? []).filter((one) => String(one.blueprint).startsWith('std/visualise'));
    expect(`its blueprint run under prod: ${JSON.stringify(ran.map((one) => one.environment))}`, ran.length === 1 && ran[0].environment === 'prod');
    const madeUnder = pane.locator('label.visual-under select');
    await shown(madeUnder, 'Made under, with what was chosen');
    expect('Made under saying prod', (await madeUnder.inputValue()) === 'prod');
    await pictured(page, 'made');
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/visualunder-failed-${side}.png` }).catch(() => undefined);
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
