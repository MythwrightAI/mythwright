// Talking with an agent on a card, in its Comments (`views/cardtalk.tsx`,
// `agents::carded`).
//
//   DAEMON=../target/debug/factory node scripts/cardtalk.mjs [out-dir]
//
// The factory's `assistant`, an agent of no project, runs on a stand-in
// package: a few lines of shell that answer by what they are asked, wait
// at a gate the check opens so that its typing line can be seen, and move
// the card with the factory's own command, as itself, where they are told
// to move it on; no agent's real program is started. Ada writes a card,
// opens its Comments and types `@assi`: the assistant is offered, said to
// answer when named. She names it and asks; while it works the line under
// the box says it is typing, and its answer is said on the card as its
// own comment. Under the box it is then said to follow what is said here.
// She answers without naming it, asking it to move the card on: it is
// typing again, answers that it moved the card, and the card is in doing
// on the board, its History saying the assistant moved it. Stop presses
// `@assistant stop` on the card, and nobody follows it then. The
// assistant's first answer is under what asked it; Ada says something
// more and replies to it under it (Reply opens a box of its own), names
// the assistant in a reply and sees its answer in that thread, tells it to
// stop there, and with five replies the earlier two fold behind `2 more
// replies`, which unfolds them. Nothing of the drawer lies over anything else. The environment variables are those
// of walkthrough.mjs; `SHOTS_TO` copies the picture of the Comments there.
import { execFile, spawn } from 'node:child_process';
import { chmod, copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardtalk-data');
const home = join(out, 'cardtalk-home');
const gate = join(home, 'go');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });

/** The stand-in package: it waits at the gate (two minutes at most), then answers by the newest thing it is asked. */
async function stand(name) {
  const dir = join(home, name);
  await mkdir(dir, { recursive: true });
  const program = join(dir, 'stand');
  await writeFile(
    program,
    `#!/bin/sh
asked=$(cat)
newest=\${asked##*is for you:}
card=$(printf '%s\\n' "$asked" | sed -n 's/^The card \\([^:]*\\):.*/\\1/p' | head -n 1)
n=0
while [ ! -f '${gate}' ] && [ $n -lt 1200 ]; do sleep 0.1; n=$((n + 1)); done
rm -f '${gate}'
case "$newest" in
  *'move it on'*)
    if out=$('${binary}' board move "$card" doing --note 'Taking it on.' 2>&1); then said="Moved $card to doing."; else said="I could not move $card: $out"; fi ;;
  *) said='Two things are left: the price and the colour.' ;;
esac
printf '{"text": "%s"}\\n' "$said"
`,
  );
  await chmod(program, 0o755);
  await writeFile(
    join(dir, 'extension.yaml'),
    `extension: ${name}
title: ${name}
description: A stand-in that answers on a card by what it is asked.
agent:
  program: ${program}
  args:
    - ["turn"]
  input: \${ turn.prompt }
  output:
    - when: \${ event.text != null }
      reply: \${ event.text }
`,
  );
  return dir;
}

const assistant = await stand('stand-assistant');
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('package', 'add', assistant);
  await cli('agent', 'add', 'assistant', '--adapter', 'stand-assistant', '--template', 'helper', '--yes');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Sell mugs', '--body', 'Mugs with the shop on them.');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.evaluate(() => (location.hash = '#/board/shop'));
  await page.locator('.board .card', { hasText: 'Sell mugs' }).click();
  const drawer = drawerAtRest(page);
  const tabOf = (name) => drawer.getByRole('tab', { name: new RegExp(`^${name}`) });
  await tabOf('Comments').click();
  const box = drawer.getByLabel('Say something on this card');
  await box.waitFor();
  const crowded = async (what) => {
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
  };

  // ── Named in the box: offered, said to answer ────────────────────────────
  await box.click();
  await page.keyboard.type('@assi');
  const offered = page.locator('.tag-offered');
  await offered.waitFor();
  const offers = (await offered.getByRole('option').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
  expect(`the assistant offered, said to answer when named, got ${JSON.stringify(offers)}`, offers.length === 1 && offers[0].includes('@assistant') && offers[0].includes('answers when named'));
  await page.keyboard.press('Enter');
  await offered.waitFor({ state: 'detached' });
  await page.keyboard.type('what is left to decide here?');
  await drawer.getByRole('button', { name: 'Say', exact: true }).click();
  await drawer.locator('.journey-spoken', { hasText: 'what is left to decide here?' }).waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });

  // ── It works: the typing line, then its answer as its own comment ────────
  const typing = drawer.locator('.card-talk .typing-line', { hasText: 'assistant is typing…' });
  await typing.waitFor();
  await crowded('while it is typing');
  await page.screenshot({ path: `${out}/cardtalk-0-typing.png` });
  await writeFile(gate, '');
  const answer = drawer.locator('.journey-spoken', { hasText: 'Two things are left: the price and the colour.' });
  await answer.waitFor();
  expect(`its answer said by it, got "${await answer.innerText()}"`, (await answer.innerText()).includes('assistant'));
  await typing.waitFor({ state: 'detached' });
  const follows = drawer.locator('.card-following', { hasText: 'assistant follows what is said here and answers without being named.' });
  await follows.waitFor();
  await page.screenshot({ path: `${out}/cardtalk-1-answered.png` });

  // ── Answered without naming it, it answers again, and moves the card ─────
  await box.fill('Good. Please move it on, the colour is blue.');
  await drawer.getByRole('button', { name: 'Say', exact: true }).click();
  await typing.waitFor();
  await writeFile(gate, '');
  await drawer.locator('.journey-spoken', { hasText: 'Moved shop-1 to doing.' }).waitFor();
  await typing.waitFor({ state: 'detached' });
  // The card is in doing on the board, come to rest there, as the agent moved it.
  const doing = page.locator('.board .column', { has: page.locator('.column-name > span', { hasText: /^doing$/ }) });
  await doing.locator('.card', { hasText: 'Sell mugs' }).waitFor();
  await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'));
  await crowded('with its answers');
  const shot = `${out}/cardtalk-2-comments.png`;
  await drawer.screenshot({ path: shot });
  if (process.env.SHOTS_TO) await copyFile(shot, join(process.env.SHOTS_TO, 'cardtalk-comments.png'));
  await tabOf('History').click();
  await drawer.locator('.journey-said', { hasText: 'assistant moved it from backlog to doing' }).waitFor();
  await page.screenshot({ path: `${out}/cardtalk-3-history.png` });

  // ── Told to stop, nobody follows ─────────────────────────────────────────
  await tabOf('Comments').click();
  await drawer.getByRole('button', { name: 'Stop assistant' }).click();
  await drawer.locator('.journey-spoken', { hasText: '@assistant stop' }).waitFor();
  await follows.waitFor({ state: 'detached' });
  await page.screenshot({ path: `${out}/cardtalk-4-stopped.png` });

  // ── Replies: under their comment, the assistant answering in the thread, folded past three ──
  const threadOf = (words) => drawer.locator('.comment-thread', { has: page.locator(':scope > ol .journey-spoken', { hasText: words }) });
  const first = threadOf('what is left to decide here?');
  expect('the assistant\'s answer under what asked it', (await first.locator('.comment-replies .journey-spoken', { hasText: 'Two things are left' }).count()) === 1);
  await box.fill('The mugs need a box.');
  await drawer.getByRole('button', { name: 'Say', exact: true }).click();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.journey-spoken.sending, .comment.sending').waitFor({ state: 'detached', timeout: 10000 });
  const boxed = threadOf('The mugs need a box.');
  await boxed.waitFor();
  const reply = async (words, named) => {
    await boxed.getByRole('button', { name: 'Reply to Ada' }).click();
    const replyBox = boxed.getByRole('textbox', { name: 'Reply to Ada' });
    await replyBox.waitFor();
    // Given the keyboard once it is drawn.
    await page.waitForFunction(() => document.activeElement?.matches('.reply-say textarea'));
    if (named) {
      await page.keyboard.type('@assi');
      await page.locator('.tag-offered').waitFor();
      await page.keyboard.press('Enter');
      await page.locator('.tag-offered').waitFor({ state: 'detached' });
    }
    if (named) await page.keyboard.type(words);
    else await replyBox.fill(words);
    await boxed.getByRole('button', { name: 'Reply', exact: true }).click();
    await replyBox.waitFor({ state: 'detached' });
    await boxed.locator('.comment-replies .journey-spoken', { hasText: words }).waitFor();
  };
  await reply('Cardboard or tin?');
  expect('a reply under its comment, said to be a reply', (await boxed.locator('.comment-replies .journey-spoken', { hasText: 'Cardboard or tin?' }).innerText()).includes('Ada replied'));
  expect('nothing of it on the card besides', (await drawer.locator('.journey-spoken', { hasText: 'Cardboard or tin?' }).count()) === 1);
  // Named in a reply, the assistant answers in that thread.
  await reply('which box is best?', true);
  await typing.waitFor();
  await writeFile(gate, '');
  await boxed.locator('.comment-replies .journey-spoken', { hasText: 'Two things are left' }).waitFor();
  await typing.waitFor({ state: 'detached' });
  expect('its answer in the thread and nowhere else', (await drawer.locator('.journey-spoken', { hasText: 'Two things are left' }).count()) === 2);
  // Told to stop in the thread, it answers nothing more there; past three replies, the earlier fold behind a line
  // saying how many.
  await reply('@assistant stop');
  await reply('With a lid.');
  const more = boxed.getByRole('button', { name: '2 more replies' });
  await more.waitFor();
  expect('three replies shown and two folded', (await boxed.locator('.comment-replies .journey-spoken').count()) === 3);
  await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'));
  await crowded('with a thread folded');
  const threadShot = `${out}/cardtalk-5-thread.png`;
  await drawer.screenshot({ path: threadShot });
  if (process.env.SHOTS_TO) await copyFile(threadShot, join(process.env.SHOTS_TO, 'cardtalk-thread.png'));
  await more.click();
  await more.waitFor({ state: 'detached' });
  expect('all five replies shown once unfolded, oldest first', JSON.stringify(await boxed.locator('.comment-replies .journey-words').allInnerTexts()) === JSON.stringify(['Cardboard or tin?', '@assistant which box is best?', 'Two things are left: the price and the colour.', '@assistant stop', 'With a lid.']));
  await page.screenshot({ path: `${out}/cardtalk-6-unfolded.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/cardtalk-failed.png` }).catch(() => {});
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
